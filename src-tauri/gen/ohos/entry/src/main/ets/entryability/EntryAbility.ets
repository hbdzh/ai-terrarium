import { RustAbility } from '@ohos-rs/ability'
import Want from '@ohos.app.ability.Want'
import { AbilityConstant } from '@kit.AbilityKit';
import { KeyboardAvoidMode } from '@kit.ArkUI';
import { deviceInfo, emitter } from '@kit.BasicServicesKit';
import { image } from '@kit.ImageKit';
import { vibrator } from '@kit.SensorServiceKit';
import { statusBarManager } from '@kit.StatusBarExtensionKit';
import window from '@ohos.window';
import picker from '@ohos.file.picker';
import fileIo from '@ohos.file.fs';
import util from '@ohos.util';
import nativeLib from 'libai_terrarium_lib.so';

interface FileBridgeRequest {
  id: number;
  action: 'saveFromTemp' | 'openText';
  defaultName?: string;
  extensions?: string[];
  tempPath?: string;
}

interface UiBridgeRequest {
  action: 'setStatusBar' | 'haptic' | 'setCloseToTray' | 'quitApp';
  lightIcons?: boolean;
  kind?: string;
  enabled?: boolean;
}

export default class EntryAbility extends RustAbility {
  // change to dynamic library name
  public moduleName: string = "ai_terrarium_lib"
  public defaultPage: boolean = false;
  public mode: 'xcomponent' | 'webview' = 'webview'
  private mainWin: window.Window | null = null;
  private keyboardHeightVp: number = 0;
  private lastInsetsJson: string = '';
  private trayRegistered: boolean = false;
  private closeToTray: boolean = true;
  private isQuitting: boolean = false;
  private statusBarClickHandler = (_eventData: emitter.EventData): void => {
    this.restoreMainWindow();
  };

  private isDesktopDevice(): boolean {
    const t = (deviceInfo.deviceType || '').toLowerCase();
    return t === '2in1' || t === 'pc' || t === 'desktop';
  }

  private async loadRawPixelMap(fileName: string): Promise<image.PixelMap> {
    const rawBytes = await this.context.resourceManager.getRawFileContent(fileName);
    const buffer = rawBytes.buffer.slice(rawBytes.byteOffset, rawBytes.byteOffset + rawBytes.byteLength);
    const imgSource = image.createImageSource(buffer);
    try {
      return await imgSource.createPixelMap();
    } finally {
      imgSource.release().catch(() => {});
    }
  }

  private async setupStatusBarTray(): Promise<void> {
    if (this.trayRegistered || !this.isDesktopDevice()) {
      return;
    }
    if (!canIUse('SystemCapability.PCService.StatusBarManager')) {
      return;
    }
    try {
      const whitePixelMap = await this.loadRawPixelMap('tray_white.png');
      const blackPixelMap = await this.loadRawPixelMap('tray_black.png');

      const icon: statusBarManager.StatusBarIcon = {
        white: whitePixelMap,
        black: blackPixelMap
      };

      const operation: statusBarManager.QuickOperation = {
        abilityName: '',
        moduleName: 'entry',
        title: 'AI Terrarium',
        height: 200
      };

      const showMenuItem: statusBarManager.StatusBarMenuItem = {
        title: '显示主窗口',
        menuAction: {
          abilityName: 'EntryAbility'
        }
      };

      const quitMenuItem: statusBarManager.StatusBarMenuItem = {
        title: '退出 AI Terrarium',
        menuAction: {
          abilityName: 'TrayQuitAbility'
        }
      };

      const groupMenus: Array<statusBarManager.StatusBarGroupMenu> = [[showMenuItem, quitMenuItem]];

      const item: statusBarManager.StatusBarItem = {
        icons: icon,
        quickOperation: operation,
        statusBarGroupMenu: groupMenus
      };

      statusBarManager.on('statusBarIconClick', this.statusBarClickHandler);
      statusBarManager.addToStatusBar(this.context, item);
      this.trayRegistered = true;
    } catch {
      // Ignore if status bar tray is unsupported on current device/OS build
    }
  }

  private cleanupStatusBarTray(): void {
    if (!this.trayRegistered) {
      return;
    }
    this.trayRegistered = false;
    try {
      statusBarManager.off('statusBarIconClick', this.statusBarClickHandler);
    } catch {
      // Ignore listener removal errors
    }
    try {
      statusBarManager.removeFromStatusBar(this.context);
    } catch {
      // Ignore removal errors
    }
  }

  private restoreWindowOnly(): void {
    if (!this.mainWin) {
      return;
    }
    try {
      this.mainWin.restore().catch(() => {});
      this.mainWin.showWindow().catch(() => {});
    } catch {
      // Ignore if main window is unavailable
    }
  }

  private restoreMainWindow(): void {
    this.restoreWindowOnly();
    try {
      const want: Want = {
        bundleName: this.context.abilityInfo.bundleName,
        abilityName: 'EntryAbility'
      };
      this.context.startAbility(want).catch(() => {});
    } catch {
      // Ignore startAbility errors
    }
  }

  private hideOrMinimizeMainWindow(): void {
    this.context.hideAbility().catch(() => {
      if (this.mainWin) {
        this.mainWin.minimize().catch(() => {});
      }
    });
  }

  private pushWindowInsets(win: window.Window): void {
    try {
      if (this.isDesktopDevice()) {
        nativeLib.updateOhosInsets(JSON.stringify({
          top: 0, right: 0, bottom: 0, left: 0, imeBottom: 0
        }));
        return;
      }
      const sysArea = win.getWindowAvoidArea(window.AvoidAreaType.TYPE_SYSTEM);
      const cutoutArea = win.getWindowAvoidArea(window.AvoidAreaType.TYPE_CUTOUT);
      const navArea = win.getWindowAvoidArea(window.AvoidAreaType.TYPE_NAVIGATION_INDICATOR);
      const kbdArea = win.getWindowAvoidArea(window.AvoidAreaType.TYPE_KEYBOARD);

      const topPx = Math.max(sysArea.topRect.height, cutoutArea.topRect.height);
      const bottomPx = Math.max(sysArea.bottomRect.height, navArea.bottomRect.height);
      const leftPx = Math.max(sysArea.leftRect.width, cutoutArea.leftRect.width);
      const rightPx = Math.max(sysArea.rightRect.width, cutoutArea.rightRect.width);
      const imePx = kbdArea.bottomRect.height;

      const uiCtx = win.getUIContext();
      const top = Math.round(uiCtx.px2vp(topPx));
      const bottom = Math.round(uiCtx.px2vp(bottomPx));
      const left = Math.round(uiCtx.px2vp(leftPx));
      const right = Math.round(uiCtx.px2vp(rightPx));
      const imeBottom = Math.max(this.keyboardHeightVp, Math.round(uiCtx.px2vp(imePx)));

      const insetsJson = JSON.stringify({ top, right, bottom, left, imeBottom });
      if (insetsJson !== this.lastInsetsJson) {
        this.lastInsetsJson = insetsJson;
        nativeLib.updateOhosInsets(insetsJson);
      }
    } catch {
      // Ignore if avoidArea is unavailable on current device
    }
  }

  private registerUiBridge(): void {
    nativeLib.registerOhosUiBridge((err: Error | null, payloadJson: string) => {
      if (err) return;
      try {
        const req = JSON.parse(payloadJson) as UiBridgeRequest;
        if (req.action === 'setStatusBar' && this.mainWin && !this.isDesktopDevice()) {
          const lightIcons = Boolean(req.lightIcons);
          try {
            this.mainWin.setWindowBackgroundColor(lightIcons ? '#FFFFFF' : '#141418');
          } catch {
            // Ignore if unsupported
          }
          this.mainWin.setWindowSystemBarProperties({
            statusBarColor: '#00000000',
            statusBarContentColor: lightIcons ? '#1D1D1F' : '#F4F4F5',
            navigationBarContentColor: lightIcons ? '#1D1D1F' : '#F4F4F5',
          }).catch(() => {});
        } else if (req.action === 'haptic') {
          const effectId =
            req.kind === 'confirm' || req.kind === 'medium'
              ? 'haptic.effect.hard'
              : 'haptic.effect.soft';
          vibrator.startVibration(
            { type: 'preset', effectId, count: 1 },
            { usage: 'touch' }
          ).catch(() => {});
        } else if (req.action === 'setCloseToTray') {
          this.closeToTray = Boolean(req.enabled);
        } else if (req.action === 'quitApp') {
          this.isQuitting = true;
          this.cleanupStatusBarTray();
          this.context.getApplicationContext().killAllProcesses().catch(() => {
            this.context.terminateSelf().catch(() => {});
          });
        }
      } catch {
        // Ignore malformed UI bridge requests
      }
    });
  }

  private registerFileBridge(): void {
    nativeLib.registerOhosFileBridge((err: Error | null, payloadJson: string) => {
      if (err) {
        return;
      }
      this.handleFileBridgeRequest(payloadJson).catch(() => {});
    });
  }

  private async handleFileBridgeRequest(payloadJson: string): Promise<void> {
    let reqId = 0;
    try {
      const req = JSON.parse(payloadJson) as FileBridgeRequest;
      reqId = req.id;
      const documentPicker = new picker.DocumentViewPicker(this.context);

      if (req.action === 'saveFromTemp') {
        const saveOptions = new picker.DocumentSaveOptions();
        if (req.defaultName) {
          saveOptions.newFileNames = [req.defaultName];
        }
        if (req.extensions && req.extensions.length > 0) {
          saveOptions.fileSuffixChoices = req.extensions.map((ext) =>
            ext.startsWith('.') ? ext : `.${ext}`
          );
        }
        const uris = await documentPicker.save(saveOptions);
        if (!uris || uris.length === 0) {
          nativeLib.resolveOhosFileBridge(reqId, true, JSON.stringify({ cancelled: true }));
          return;
        }
        const destFile = fileIo.openSync(
          uris[0],
          fileIo.OpenMode.READ_WRITE | fileIo.OpenMode.CREATE | fileIo.OpenMode.TRUNC
        );
        try {
          const srcFile = fileIo.openSync(req.tempPath!, fileIo.OpenMode.READ_ONLY);
          try {
            const chunkSize = 65536;
            const buf = new ArrayBuffer(chunkSize);
            while (true) {
              const readLen = fileIo.readSync(srcFile.fd, buf);
              if (readLen <= 0) {
                break;
              }
              fileIo.writeSync(
                destFile.fd,
                readLen === chunkSize ? buf : buf.slice(0, readLen)
              );
            }
          } finally {
            fileIo.closeSync(srcFile);
          }
        } finally {
          fileIo.closeSync(destFile);
        }
        nativeLib.resolveOhosFileBridge(reqId, true, JSON.stringify({ cancelled: false }));
        return;
      }

      if (req.action === 'openText') {
        const selectOptions = new picker.DocumentSelectOptions();
        selectOptions.maxSelectNumber = 1;
        if (req.extensions && req.extensions.length > 0) {
          selectOptions.fileSuffixFilters = req.extensions.map((ext) =>
            ext.startsWith('.') ? ext : `.${ext}`
          );
        }
        const uris = await documentPicker.select(selectOptions);
        if (!uris || uris.length === 0) {
          nativeLib.resolveOhosFileBridge(reqId, true, JSON.stringify({ cancelled: true }));
          return;
        }
        const uri = uris[0];
        const file = fileIo.openSync(uri, fileIo.OpenMode.READ_ONLY);
        let text = '';
        try {
          const chunkSize = 65536;
          const buf = new ArrayBuffer(chunkSize);
          const chunks: Uint8Array[] = [];
          let totalBytes = 0;
          while (true) {
            const readLen = fileIo.readSync(file.fd, buf);
            if (readLen <= 0) {
              break;
            }
            chunks.push(new Uint8Array(buf.slice(0, readLen)));
            totalBytes += readLen;
          }
          const merged = new Uint8Array(totalBytes);
          let offset = 0;
          for (const chunk of chunks) {
            merged.set(chunk, offset);
            offset += chunk.byteLength;
          }
          const decoder = util.TextDecoder.create('utf-8');
          text = decoder.decodeToString(merged);
        } finally {
          fileIo.closeSync(file);
        }
        const fileName = uri.split('/').pop() ?? 'imported';
        nativeLib.resolveOhosFileBridge(
          reqId,
          true,
          JSON.stringify({ cancelled: false, name: decodeURIComponent(fileName), content: text })
        );
        return;
      }

      nativeLib.resolveOhosFileBridge(reqId, false, `Unsupported file action: ${req.action}`);
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (reqId > 0) {
        nativeLib.resolveOhosFileBridge(reqId, false, msg);
      }
    }
  }

  async onCreate(want: Want, launchParam: AbilityConstant.LaunchParam): Promise<void> {
    if (this.context?.filesDir) {
      nativeLib.setOhosFilesDir(this.context.filesDir);
    }
    await super.onCreate(want, launchParam);
    this.registerFileBridge();
    this.registerUiBridge();
  }

  async onWindowStageCreate(windowStage: window.WindowStage): Promise<void> {
    const mainWin = windowStage.getMainWindowSync();
    this.mainWin = mainWin;
    const isDesktop = this.isDesktopDevice();
    AppStorage.setOrCreate('isHarmonyDesktop', isDesktop);
    if (!isDesktop) {
      await mainWin.setWindowLayoutFullScreen(true);
      this.pushWindowInsets(mainWin);
      mainWin.on('avoidAreaChange', () => {
        this.pushWindowInsets(mainWin);
      });
      mainWin.on('keyboardHeightChange', (heightPx: number) => {
        this.keyboardHeightVp = Math.round(mainWin.getUIContext().px2vp(heightPx));
        this.pushWindowInsets(mainWin);
      });
    } else {
      await mainWin.setWindowLayoutFullScreen(false);
    }
    await super.onWindowStageCreate(windowStage);
    await windowStage.loadContent('pages/Index');
    try {
      mainWin.setWindowBackgroundColor(isDesktop ? '#00000000' : '#FFFFFF');
    } catch {
      // Ignore if unsupported
    }
    if (!isDesktop) {
      try {
        mainWin.getUIContext().setKeyboardAvoidMode(KeyboardAvoidMode.RESIZE);
      } catch {
        // Ignore if unsupported
      }
    } else {
      this.setupStatusBarTray().catch(() => {});
    }
  }

  onNewWant(want: Want, launchParam: AbilityConstant.LaunchParam): void {
    super.onNewWant(want, launchParam);
    if (this.isDesktopDevice()) {
      this.restoreWindowOnly();
    }
  }

  onPrepareToTerminate(): boolean {
    if (this.isQuitting || !this.isDesktopDevice() || !this.trayRegistered) {
      return false;
    }
    let shouldMinimizeToTray = this.closeToTray;
    try {
      shouldMinimizeToTray = nativeLib.getOhosCloseToTray();
    } catch {
      // Keep cached closeToTray value
    }
    if (!shouldMinimizeToTray) {
      this.cleanupStatusBarTray();
      return false;
    }
    this.hideOrMinimizeMainWindow();
    return true;
  }

  onDestroy(): void | Promise<void> {
    this.cleanupStatusBarTray();
    return super.onDestroy();
  }
}
