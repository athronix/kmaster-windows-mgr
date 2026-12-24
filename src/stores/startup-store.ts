import { defineStore } from 'pinia';

import type {
  StartupCatalog,
  StartupChangePlan,
  StartupChangeResult,
  StartupDesiredState,
} from '@/lib/models/startup/startup';
import { StartupService } from '@/lib/services/startup/startup-service';
import { parseCommandError } from '@/lib/utils/diagnostics/error';
import {
  isManageableStartupArtifact,
  reconcileStartupDraft,
  resolveStartupScheme,
  startupDraftStatesForPreset,
  startupPendingChanges,
  type StartupDraftState,
  type StartupDraftStates,
  type StartupPendingChange,
  type StartupPresetScheme,
  type StartupScheme,
} from '@/lib/utils/startup/startup-draft';

import { useAppStore } from './app-store';

interface StartupState {
  catalog: StartupCatalog | null;
  desiredStates: StartupDraftStates;
  scheme: StartupScheme;
  activeView: 'items' | 'pending';
  scanning: boolean;
  cancelling: boolean;
  preparingChange: boolean;
  executingChange: boolean;
  cancellingChange: boolean;
  pendingPlan: StartupChangePlan | null;
  lastChangeResult: StartupChangeResult | null;
}

export const useStartupStore = defineStore('startup', {
  state: (): StartupState => ({
    catalog: null,
    desiredStates: {},
    scheme: 'current',
    activeView: 'items',
    scanning: false,
    cancelling: false,
    preparingChange: false,
    executingChange: false,
    cancellingChange: false,
    pendingPlan: null,
    lastChangeResult: null,
  }),
  getters: {
    pendingChanges(state): StartupPendingChange[] {
      return startupPendingChanges(state.catalog, state.desiredStates);
    },
    pendingChangeCount(): number {
      return this.pendingChanges.length;
    },
  },
  actions: {
    resetDraft() {
      this.scheme = 'current';
      this.activeView = 'items';
      this.desiredStates = this.catalog ? startupDraftStatesForPreset(this.catalog, 'current') : {};
    },
    reconcileDraft() {
      if (!this.catalog) {
        this.desiredStates = {};
        return;
      }
      this.desiredStates = reconcileStartupDraft(this.catalog, this.desiredStates, this.scheme);
      const preferred: StartupPresetScheme = this.scheme === 'smart' ? 'smart' : 'current';
      this.scheme = resolveStartupScheme(this.catalog, this.desiredStates, preferred);
      if (!this.pendingChanges.length && this.activeView === 'pending') this.activeView = 'items';
    },
    applyScheme(scheme: StartupPresetScheme) {
      if (!this.catalog) return;
      this.scheme = scheme;
      this.desiredStates = startupDraftStatesForPreset(this.catalog, scheme);
      if (!this.pendingChanges.length && this.activeView === 'pending') this.activeView = 'items';
    },
    setArtifactDesiredState(itemId: string, state: StartupDraftState) {
      if (!this.catalog) return;
      const artifact = this.catalog.artifacts.find(item => item.itemId === itemId);
      if (!artifact || !isManageableStartupArtifact(artifact)) return;
      if (this.desiredStates[itemId] === state) return;
      this.desiredStates = { ...this.desiredStates, [itemId]: state };
      this.scheme = resolveStartupScheme(
        this.catalog,
        this.desiredStates,
        this.scheme === 'smart' ? 'smart' : 'current'
      );
      if (!this.pendingChanges.length && this.activeView === 'pending') this.activeView = 'items';
    },
    setArtifactsDesiredState(itemIds: string[], state: StartupDraftState) {
      if (!this.catalog || !itemIds.length) return;
      const manageable = new Set(
        this.catalog.artifacts.filter(isManageableStartupArtifact).map(artifact => artifact.itemId)
      );
      const next = { ...this.desiredStates };
      let changed = false;
      for (const itemId of itemIds) {
        if (!manageable.has(itemId) || next[itemId] === state) continue;
        next[itemId] = state;
        changed = true;
      }
      if (!changed) return;
      this.desiredStates = next;
      this.scheme = resolveStartupScheme(
        this.catalog,
        this.desiredStates,
        this.scheme === 'smart' ? 'smart' : 'current'
      );
      if (!this.pendingChanges.length && this.activeView === 'pending') this.activeView = 'items';
    },
    showPendingView() {
      if (this.pendingChanges.length) this.activeView = 'pending';
    },
    showItemsView() {
      this.activeView = 'items';
    },
    async scan() {
      if (this.scanning) return;
      const appStore = useAppStore();
      this.scanning = true;
      this.cancelling = false;
      appStore.clearError();
      try {
        this.catalog = await StartupService.scanCatalog();
        this.pendingPlan = null;
        this.lastChangeResult = null;
        this.resetDraft();
      } catch (error) {
        if (parseCommandError(error)?.code !== 'operationCancelled') appStore.reportError(error);
      } finally {
        this.scanning = false;
        this.cancelling = false;
      }
    },
    async cancelScan() {
      if (!this.scanning || this.cancelling) return;
      this.cancelling = true;
      try {
        await StartupService.cancelCatalogScan();
      } catch (error) {
        useAppStore().reportError(error);
        this.cancelling = false;
      }
    },
    async prepareChange(itemIds: string[], desiredState: StartupDesiredState) {
      if (!this.catalog || this.preparingChange || this.executingChange) return;
      this.preparingChange = true;
      this.pendingPlan = null;
      useAppStore().clearError();
      try {
        try {
          this.pendingPlan = await StartupService.prepareChange({
            scanId: this.catalog.scanId,
            itemIds,
            desiredState,
          });
        } catch (error) {
          // Another window or a background scan can replace the single native
          // catalog session. Refresh once and retry with the current scan ID
          // instead of surfacing a stale-session validation error.
          if (parseCommandError(error)?.code !== 'invalidInput') throw error;
          await this.scan();
          if (!this.catalog) return;
          this.pendingPlan = await StartupService.prepareChange({
            scanId: this.catalog.scanId,
            itemIds,
            desiredState,
          });
        }
      } catch (error) {
        if (parseCommandError(error)?.code !== 'operationCancelled') useAppStore().reportError(error);
      } finally {
        this.preparingChange = false;
        this.cancellingChange = false;
      }
    },
    clearPendingPlan() {
      if (this.executingChange) return;
      this.pendingPlan = null;
    },
    async executeChange(authorizationPrompt: string) {
      if (!this.pendingPlan || this.executingChange) return;
      const planId = this.pendingPlan.planId;
      this.executingChange = true;
      this.lastChangeResult = null;
      useAppStore().clearError();
      try {
        const result = await StartupService.executeChange(planId, authorizationPrompt);
        if (result.catalog) {
          this.catalog = result.catalog;
          this.reconcileDraft();
        }
        this.lastChangeResult = result;
      } catch (error) {
        if (parseCommandError(error)?.code !== 'operationCancelled') useAppStore().reportError(error);
      } finally {
        this.pendingPlan = null;
        this.executingChange = false;
        this.cancellingChange = false;
      }
    },
    async cancelChange() {
      if ((!this.preparingChange && !this.executingChange) || this.cancellingChange) {
        return;
      }
      this.cancellingChange = true;
      try {
        await StartupService.cancelChange();
      } catch (error) {
        if (parseCommandError(error)?.code !== 'operationCancelled') useAppStore().reportError(error);
        this.cancellingChange = false;
      }
    },
  },
});
