import { DefaultXComponent } from '@ohos-rs/ability';
import nativeLib from 'libai_terrarium_lib.so';

@Entry
@Component
struct Index {
  @StorageProp('isHarmonyDesktop') isDesktop: boolean = false;

  onBackPress(): boolean {
    try {
      return nativeLib.onOhosBackPress();
    } catch {
      return false;
    }
  }

  build() {
    Row() {
      Column() {
        DefaultXComponent()
      }
      .width('100%')
      .height('100%')
      .backgroundBlurStyle(this.isDesktop ? BlurStyle.Regular : BlurStyle.NONE)
    }
    .width('100%')
    .height('100%')
    .backgroundColor(this.isDesktop ? Color.Transparent : Color.White)
  }
}
