import { DestroyRef, inject, Injectable } from "@angular/core";
import { ReactionRun } from "./reaction-run";
import { ReactionScript } from "../../../engine/animation/reaction-script";
import { LabRenderer } from "../../../engine/lab-renderer";

@Injectable()
export class RunConductor {
    private readonly run = inject(ReactionRun);
    private readonly renderer = inject(LabRenderer);
    private readonly destroyRef = inject(DestroyRef);

    bind(animated: () => boolean): void {
        this.destroyRef.onDestroy(this.run.attach({
            start: (script: ReactionScript) => this.renderer.beginRun(script, animated()),
            pause: () => this.renderer.pauseRun(),
            resume: () => this.renderer.resumeRun(),
            seek: (seconds: number) => this.renderer.seekRun(seconds),
            stop: () => this.renderer.endRun()
        }));
        this.destroyRef.onDestroy(this.renderer.onFrame(() => this.run.tick(this.renderer.runSeconds)));
        this.destroyRef.onDestroy(this.renderer.onRunFinished(() => this.run.markFinished()));
    }
}