import { LengthMetricsUnit } from '@kit.ArkUI';
import { fileIo as fs } from '@kit.CoreFileKit';
import { vibrator } from '@kit.SensorServiceKit';
import engine from 'libpocketcw.so';

interface PanelInfo {
  keys: Array<Array<string | number>>;
  back: boolean;
  text: string;
}

class KeyRegion {
  key: string;
  label: string;
  x: number;
  y: number;
  w: number;
  h: number;
  constructor(row: Array<string | number>, sx: number, sy: number) {
    this.key = row[0] as string;
    this.label = row[1] as string;
    this.x = Number(row[2]) / sx;
    this.y = Number(row[3]) / sy;
    this.w = Number(row[4]) / sx;
    this.h = Number(row[5]) / sy;
  }
}

@Entry
@Component
struct Index {
  private ctx: CanvasRenderingContext2D = new CanvasRenderingContext2D(new RenderingContextSettings(true), LengthMetricsUnit.PX);
  private buffer: ArrayBuffer = new ArrayBuffer(0);
  private frame?: ImageData;
  @State canvasWidth: number = 1;
  @State canvasHeight: number = 1;
  @State zoomX: number = 1;
  @State zoomY: number = 1;
  private repaint: number = -1;
  private path: string = '';
  private ready: boolean = false;
  private visible: boolean = true;
  private canDraw: boolean = false;
  private poll: number = -1;
  private saveTask: number = -1;
  private finger: number = -1;
  private sx: number = 1;
  private sy: number = 1;
  private back: boolean = false;
  @State fatal: boolean = false;
  @State buttons: KeyRegion[] = [];
  @State warning: string = '';
  @State night: boolean = false;

  aboutToAppear(): void {
    this.path = this.getUIContext().getHostContext()?.filesDir + '/calculator.json';
  }

  private restore(): string {
    try {
      if (fs.accessSync(this.path) && fs.statSync(this.path).size <= 2000000) {
        return fs.readTextSync(this.path);
      }
    } catch (_) {
      this.warning = '无法读取上次的计算记录';
    }
    return '';
  }

  private save(): void {
    clearTimeout(this.saveTask);
    this.saveTask = -1;
    if (!this.ready) return;
    const next = this.path + '.tmp';
    try {
      const file = fs.openSync(next, fs.OpenMode.CREATE | fs.OpenMode.TRUNC | fs.OpenMode.WRITE_ONLY);
      try {
        const snapshot = engine.snapshot(0);
        fs.writeSync(file.fd, snapshot);
      } finally {
        fs.closeSync(file);
      }
      fs.renameSync(next, this.path);
      this.warning = '';
    } catch (_) {
      this.warning = '无法保存计算记录';
    }
  }

  private hide(): void {
    if (!this.visible) return;
    this.visible = false;
    if (this.ready) engine.touch(3, 0, 0, Date.now());
    this.finger = -1;
    clearTimeout(this.repaint);
    this.repaint = -1;
    clearTimeout(this.poll);
    this.poll = -1;
    this.save();
  }

  onPageHide(): void { this.hide(); }
  aboutToDisappear(): void {
    this.hide();
    this.frame = undefined;
  }
  onPageShow(): void {
    this.visible = true;
    if (this.ready) this.update(engine.touch(4, 0, 0, Date.now()), true);
  }
  onBackPress(): boolean {
    if (!this.ready || !this.back) return false;
    this.update(engine.input('↶', Date.now()));
    return true;
  }

  private resize(w: number, h: number): void {
    if (!(w >= 1 && h >= 1)) return;
    // Render at up to 3 pixels per vp. ArkUI scales the finished layer.
    // Keep input on the unscaled parent so coordinates stay in vp.
    const ui = this.getUIContext();
    const scale = Math.min(3, ui.vp2px(1), Math.sqrt(2200000 / (w * h)));
    const width = Math.max(1, Math.round(w * scale));
    const height = Math.max(1, Math.round(h * scale));
    this.canvasWidth = ui.px2vp(width);
    this.canvasHeight = ui.px2vp(height);
    this.zoomX = w / this.canvasWidth;
    this.zoomY = h / this.canvasHeight;
    this.sx = width / w;
    this.sy = height / h;
    this.finger = -1;
    try {
      // ImageData is RGBA on both the device and the desktop ArkUI previewer.
      this.buffer = new ArrayBuffer(width * height * 4);
      this.frame = new ImageData(width, height, new Uint8ClampedArray(this.buffer), LengthMetricsUnit.PX);
      if (!this.ready) {
        this.ready = engine.start(width, height, this.restore(), Date.now());
        if (!this.ready) { this.fatal = true; return; }
      }
      this.update(engine.touch(5, width, height, Date.now()), true);
    } catch (_) {
      this.fatal = true;
    }
  }

  private paint(): void {
    if (this.ready && this.canDraw && this.visible && this.frame && engine.draw(this.buffer)) {
      try {
        this.ctx.putImageData(this.frame, 0, 0);
      } catch (_) {
        this.fatal = true;
      }
    }
  }

  private update(flags: number, refresh: boolean = false, tick: boolean = false): void {
    this.night = (flags & 8) !== 0;
    if ((flags & 1) !== 0 || refresh) {
      const info = JSON.parse(engine.snapshot(1)) as PanelInfo;
      this.back = info.back;
      this.buttons = info.keys.map((row: Array<string | number>): KeyRegion => new KeyRegion(row, this.sx, this.sy));
      if ((flags & 1) !== 0) {
        clearTimeout(this.saveTask);
        this.saveTask = setTimeout(() => this.save(), 350);
      }
    }
    if ((flags & 4) !== 0) {
      try {
        vibrator.startVibration({ type: 'time', duration: 12 }, { usage: 'touch' })
          .catch(() => {});
      } catch (_) { /* A device without a haptic motor is still usable. */ }
    }
    if ((flags & 2) !== 0 && this.poll === -1 && this.visible) {
      this.poll = setTimeout(() => {
        this.poll = -1;
        if (this.ready && this.visible) this.update(engine.touch(4, 0, 0, Date.now()), false, true);
      }, 16);
    }
    // Repeating keys and background calculations may be polled without
    // changing the display. Coalesce input and draw once when it changes.
    if (tick && (flags & 3) === 2) return;
    if (this.repaint === -1 && this.visible) {
      this.repaint = setTimeout(() => {
        this.repaint = -1;
        this.paint();
      }, 12);
    }
  }

  private pointer(event: TouchEvent): void {
    if (!this.ready) return;
    if (event.type === TouchType.Cancel) {
      this.finger = -1;
      this.update(engine.touch(3, 0, 0, Date.now()));
      return;
    }
    const points = event.changedTouches.length > 0 ? event.changedTouches : event.touches;
    for (const p of points) {
      if (event.type === TouchType.Down && this.finger < 0) this.finger = p.id;
      if (p.id !== this.finger) continue;
      const action = event.type === TouchType.Down ? 0 : event.type === TouchType.Up ? 1 : 2;
      if (action === 1) this.finger = -1;
      this.update(engine.touch(action, p.x * this.sx, p.y * this.sy, Date.now()));
      break;
    }
  }

  @Builder
  accessiblePanel() {
    Stack({ alignContent: Alignment.TopStart }) {
      ForEach(this.buttons, (b: KeyRegion) => {
        if (b.key.length > 0) {
          Button(b.label).width(b.w).height(b.h).position({ x: b.x, y: b.y })
            .onClick(() => this.update(engine.input(b.key, Date.now())))
        } else {
          Text(b.label).width(b.w).height(b.h).position({ x: b.x, y: b.y })
        }
      })
    }.width('100%').height('100%')
  }

  build() {
    Stack({ alignContent: Alignment.Top }) {
      if (this.fatal) {
        Text('显示初始化失败，请重新打开计算器').margin(20)
      } else {
        Stack({ alignContent: Alignment.TopStart }) {
          Canvas(this.ctx)
            .width(this.canvasWidth).height(this.canvasHeight)
            .scale({ x: this.zoomX, y: this.zoomY, centerX: 0, centerY: 0 })
            .hitTestBehavior(HitTestMode.None)
            .onReady(() => { this.canDraw = true; this.paint(); })
        }.width('100%').height('100%')
          .onAreaChange((_: Area, area: Area) => this.resize(Number(area.width), Number(area.height)))
          .onTouch((event: TouchEvent) => this.pointer(event))
          .accessibilityVirtualNode(this.accessiblePanel())
        if (this.warning.length > 0) {
          Text(this.warning).backgroundColor('#F7DAB1').fontColor('#312618').fontSize(13).padding(4)
            .hitTestBehavior(HitTestMode.None)
        }
      }
    }.width('100%').height('100%').backgroundColor(this.night ? '#272A2D' : '#EAEAE5')
  }
}
