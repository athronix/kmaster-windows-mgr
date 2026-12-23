/**
 * Verifies that public product names, bundle identifiers, binary names, and
 * required brand assets remain consistent across the frontend, Tauri, and CLI
 * entry points.
 *
 * Run with `pnpm check:identity`. The command throws with the mismatched field
 * or missing asset when a product identity regression is detected.
 */
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const projectRoot = process.cwd();

function readJson(relativePath) {
  return JSON.parse(readFileSync(join(projectRoot, relativePath), 'utf8'));
}

function readText(relativePath) {
  return readFileSync(join(projectRoot, relativePath), 'utf8');
}

function assertEqual(actual, expected, label) {
  if (actual !== expected) {
    throw new Error(`${label} must be ${JSON.stringify(expected)}, received ${JSON.stringify(actual)}.`);
  }
}

function assertContains(content, expected, label) {
  if (!content.includes(expected)) {
    throw new Error(`${label} must contain ${JSON.stringify(expected)}.`);
  }
}

function assertDoesNotContain(content, unexpected, label) {
  if (content.includes(unexpected)) {
    throw new Error(`${label} must not contain ${JSON.stringify(unexpected)}.`);
  }
}

function assertExists(relativePath) {
  if (!existsSync(join(projectRoot, relativePath))) {
    throw new Error(`Required product asset is missing: ${relativePath}.`);
  }
}

const brand = readJson('brand/product.json');
const packageJson = readJson('package.json');
const tauriConfig = readJson('src-tauri/tauri.conf.json');
const tauriWindowsConfig = readJson('src-tauri/tauri.windows.conf.json');
const tauriMacosConfig = readJson('src-tauri/tauri.macos.conf.json');
const tauriLinuxConfig = readJson('src-tauri/tauri.linux.conf.json');
const tauriManifest = readText('src-tauri/Cargo.toml');
const cliManifest = readText('src-tauri/crates/mangodisk-cli/Cargo.toml');
const readme = readText('README.md');
const indexHtml = readText('index.html');
const tauriLibrary = readText('src-tauri/src/lib.rs');
const coreLibrary = readText('src-tauri/crates/mangodisk-core/src/lib.rs');
const tauriMain = readText('src-tauri/src/main.rs');
const applicationShell = readText('src/lib/models/shell/application-shell.ts');
const chineseLocale = readJson('src/locales/zh-CN.json');
const macosChangeTracking = readText('src-tauri/crates/mangodisk-platform/src/macos/change_tracking.rs');

assertEqual(brand.displayName, '虚拟机管家', 'brand display name');
assertEqual(brand.shortName, '虚拟机管家', 'brand short name');
assertEqual(brand.displayNameEn, 'KmasterMgr', 'brand English name');
assertEqual(brand.shortNameEn, 'KmasterMgr', 'brand English short name');
assertEqual(brand.bundleIdentifier, 'tech.sanway.kmaster', 'brand bundle identifier');
assertEqual(brand.binaryName, 'KmasterMgr', 'brand binary name');
assertEqual(packageJson.name, 'kmastermgr', 'npm package name');
assertEqual(tauriConfig.productName, brand.displayNameEn, 'Tauri product name');
assertEqual(tauriConfig.identifier, brand.bundleIdentifier, 'Tauri bundle identifier');
assertContains(
  coreLibrary,
  `pub const APPLICATION_IDENTIFIER: &str = "${brand.bundleIdentifier}";`,
  'Core application identifier'
);
assertEqual(tauriConfig.mainBinaryName, brand.binaryName, 'Tauri binary name');
assertEqual(tauriConfig.app?.windows?.[0]?.title, brand.displayName, 'main window title');
assertEqual(tauriWindowsConfig.app?.windows?.[0]?.title, brand.displayName, 'Windows window title');
assertEqual(tauriMacosConfig.app?.windows?.[0]?.title, brand.displayName, 'macOS window title');
assertEqual(tauriLinuxConfig.app?.windows?.[0]?.title, brand.displayName, 'Linux window title');

assertContains(tauriManifest, 'name = "mangodisk"', 'Tauri package manifest');
assertContains(tauriManifest, 'name = "mangodisk_lib"', 'Tauri library manifest');
assertContains(cliManifest, 'name = "mangodisk-cli"', 'CLI package manifest');
assertContains(cliManifest, 'name = "kmaster"', 'CLI binary manifest');

assertExists('public/kmaster.png');
assertExists('src/components/icons/md-icon-kmaster.vue');
assertExists('brand/product.json');

assertContains(readme, 'kmaster clean', 'README CLI usage');
assertContains(indexHtml, `<title>${brand.displayName}</title>`, 'HTML application title');
assertContains(indexHtml, `<strong>${brand.displayName}</strong>`, 'HTML startup product name');
assertEqual(chineseLocale.common?.appName, brand.displayName, 'frontend localized application name');
assertContains(applicationShell, "APP_NAME_KEY = 'common.appName'", 'frontend application name key');
assertDoesNotContain(indexHtml, 'KMaster Windows Manager', 'HTML application shell stale name');
assertDoesNotContain(applicationShell, 'KMaster Windows Manager', 'frontend stale application name');
assertContains(tauriMain, 'mangodisk_lib', 'Tauri entry point');
assertContains(tauriLibrary, 'mangodisk_core', 'Tauri library');
assertContains(macosChangeTracking, 'app.mangodisk.cache-dirty-monitor', 'macOS cache monitor identity');

console.log('Product identity is consistent.');
