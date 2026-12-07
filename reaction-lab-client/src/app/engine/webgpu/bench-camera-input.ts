import { BenchCanvas } from "./renderer-module";

interface CanvasPoint {
    readonly x: number;
    readonly y: number;
}

const BUTTON_BY_BIT: readonly (readonly [bit: number, button: number])[] = [[1, 0], [4, 1], [2, 2]];
const HELD_BUTTONS = 7;
const LINE_SCROLL_FACTOR = 10;
const MAC_SCROLL_FACTOR = 3;

export class BenchCameraInput {
    private readonly document: Document;
    private readonly view: Window;
    private readonly scrollFactor: number;
    private readonly fingers = new Set<number>();

    private heldButtons = 0;
    private tracking = false;

    constructor(
        private readonly element: HTMLElement,
        private readonly canvas: HTMLCanvasElement,
        private readonly bench: () => BenchCanvas
    ) {
        this.document = element.ownerDocument;
        this.view = this.document.defaultView ?? window;
        this.scrollFactor = /Mac/.test(this.view.navigator.platform) ? MAC_SCROLL_FACTOR : 1;
        element.style.touchAction = 'none';
        element.style.userSelect = 'none';
        element.addEventListener('pointerdown', this.onDown);
        element.addEventListener('wheel', this.onWheel, { passive: false });
        element.addEventListener('contextmenu', this.onContextMenu);
        this.view.addEventListener('blur', this.onBlur);
    }

    dispose(): void {
        this.untrack();
        this.element.style.touchAction = '';
        this.element.style.userSelect = '';
        this.element.removeEventListener('pointerdown', this.onDown);
        this.element.removeEventListener('wheel', this.onWheel);
        this.element.removeEventListener('contextmenu', this.onContextMenu);
        this.view.removeEventListener('blur', this.onBlur);
    }

    private readonly onDown = (event: PointerEvent): void => {
        const point = this.pointOf(event);

        if (event.pointerType === 'touch') {
            this.fingers.add(event.pointerId);
            this.bench().touch_down(event.pointerId, point.x, point.y);
        } else {
            this.bench().move_pointer(point.x, point.y);
            this.follow(event.buttons, point);
        }

        this.track();
    };

    private readonly onMove = (event: PointerEvent): void => {
        const point = this.pointOf(event);

        if (event.pointerType !== 'touch') {
            this.bench().move_pointer(point.x, point.y);
            this.follow(event.buttons, point);
        } else if (this.fingers.has(event.pointerId)) {
            this.bench().touch_move(event.pointerId, point.x, point.y);
        }
    };

    private readonly onUp = (event: PointerEvent): void => {
        if (event.pointerType !== 'touch') {
            this.follow(event.buttons, this.pointOf(event));
        } else if (this.fingers.delete(event.pointerId)) {
            this.bench().touch_up(event.pointerId);
        }

        if (this.heldButtons === 0 && this.fingers.size === 0) {
            this.untrack();
        }
    };

    private readonly onCancel = (event: PointerEvent): void => {
        if (event.pointerType === 'touch' && this.fingers.delete(event.pointerId)) {
            this.bench().touch_up(event.pointerId);
        } else if (event.pointerType !== 'touch') {
            this.heldButtons = 0;
            this.bench().cancel_input();
        }

        if (this.heldButtons === 0 && this.fingers.size === 0) {
            this.untrack();
        }
    };

    private readonly onWheel = (event: WheelEvent): void => {
        const point = this.pointOf(event);
        const lines = event.deltaMode === WheelEvent.DOM_DELTA_LINE && !event.ctrlKey;

        event.preventDefault();
        this.bench().scroll(event.deltaY * this.scrollFactor * (lines ? LINE_SCROLL_FACTOR : 1), event.ctrlKey, point.x, point.y);
    };

    private readonly onContextMenu = (event: Event): void => {
        event.preventDefault();
    };

    private readonly onBlur = (): void => {
        this.heldButtons = 0;
        this.fingers.clear();
        this.untrack();
        this.bench().cancel_input();
    };

    private follow(buttons: number, point: CanvasPoint): void {
        for (const [bit, button] of BUTTON_BY_BIT) {
            const held = (buttons & bit) !== 0;

            if (held && (this.heldButtons & bit) === 0) {
                this.bench().press(button, point.x, point.y);
            } else if (!held && (this.heldButtons & bit) !== 0) {
                this.bench().release(button, point.x, point.y);
            }
        }

        this.heldButtons = buttons & HELD_BUTTONS;
    }

    private track(): void {
        if (!this.tracking) {
            this.tracking = true;
            this.document.addEventListener('pointermove', this.onMove);
            this.document.addEventListener('pointerup', this.onUp);
            this.document.addEventListener('pointercancel', this.onCancel);
        }
    }

    private untrack(): void {
        if (this.tracking) {
            this.tracking = false;
            this.document.removeEventListener('pointermove', this.onMove);
            this.document.removeEventListener('pointerup', this.onUp);
            this.document.removeEventListener('pointercancel', this.onCancel);
        }
    }

    private pointOf(event: MouseEvent): CanvasPoint {
        const bounds = this.canvas.getBoundingClientRect();

        return { x: event.clientX - bounds.left, y: event.clientY - bounds.top };
    }
}
