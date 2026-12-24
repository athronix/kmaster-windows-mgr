import { invoke } from '@tauri-apps/api/core';
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';

export class BoostBallService {
  static setVisible(visible: boolean): Promise<void> {
    return invoke<void>('boost_ball_set_visible', { visible });
  }

  static setExpanded(expanded: boolean): Promise<void> {
    return invoke<void>('boost_ball_set_expanded', { expanded });
  }

  static showMenu(): Promise<void> {
    return invoke<void>('boost_ball_show_menu');
  }

  static openMain(): Promise<void> {
    return invoke<void>('boost_ball_open_main');
  }

  static startDrag(): Promise<void> {
    return getCurrentWindow().startDragging();
  }

  static onMenuAction(handler: (action: string) => void): Promise<UnlistenFn> {
    return listen<string>('boost-ball-menu-action', event => handler(event.payload));
  }

  static notifySettingsChanged(): Promise<void> {
    return emit('app-settings-changed');
  }
}
