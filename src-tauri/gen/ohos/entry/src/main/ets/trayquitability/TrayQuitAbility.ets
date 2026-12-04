import { AbilityConstant, UIAbility, Want } from '@kit.AbilityKit';
import nativeLib from 'libai_terrarium_lib.so';

export default class TrayQuitAbility extends UIAbility {
  onCreate(_want: Want, _launchParam: AbilityConstant.LaunchParam): void {
    try {
      nativeLib.onOhosTrayAction('prepare_quit');
    } catch {
      // Ignore if native library bridge is unavailable
    }
    this.context.getApplicationContext().killAllProcesses().catch(() => {
      this.context.terminateSelf().catch(() => {});
    });
  }
}
