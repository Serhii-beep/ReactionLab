export type FrameTick = (time: number) => void;

export class AnimationFrames {
    private tick: FrameTick | null = null;
    private request: number | null = null;

    constructor(private readonly view: Window) {}

    run(tick: FrameTick | null): void {
        this.tick = tick;

        if (tick === null && this.request !== null) {
            this.view.cancelAnimationFrame(this.request);
            this.request = null;
        } else if (tick !== null && this.request === null) {
            this.request = this.view.requestAnimationFrame(this.onFrame);
        }
    }

    private readonly onFrame = (time: number): void => {
        this.request = null;

        if (this.tick !== null) {
            this.request = this.view.requestAnimationFrame(this.onFrame);
            this.tick(time);
        }
    };
}
