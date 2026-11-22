use glam::DVec2;

use crate::active_pointer::ActivePointer;
use crate::drag_actions::DragActions;
use crate::held_mouse_buttons::HeldMouseButtons;
use crate::orbit_controls::OrbitControls;
use crate::pointer_id::PointerId;

pub(crate) struct DragGesture {
    pointers: Vec<ActivePointer>,
    actions: DragActions,
    needs_update: bool,
    start_position: DVec2,
    last_position: DVec2,
    pinch_distance: f64,
    element_width: f64,
    element_height: f64,
}

impl DragGesture {
    const DRAG_DOLLY_STEPS_PER_PIXEL: f64 = 1.0 / 8.0;

    pub(crate) fn new(element_width: f64, element_height: f64) -> Self {
        Self {
            pointers: Vec::new(),
            actions: DragActions::default(),
            needs_update: true,
            start_position: DVec2::ZERO,
            last_position: DVec2::ZERO,
            pinch_distance: 0.0,
            element_width,
            element_height,
        }
    }

    pub(crate) fn is_active(&self) -> bool {
        !self.pointers.is_empty()
    }

    pub(crate) fn holds(&self, id: PointerId) -> bool {
        self.pointers.iter().any(|pointer| pointer.id == id)
    }

    pub(crate) fn measure(&mut self, element_width: f64, element_height: f64) {
        self.element_width = element_width;
        self.element_height = element_height;
    }

    pub(crate) fn normalized(&self, position: DVec2) -> DVec2 {
        DVec2::new(position.x / self.element_width * 2.0 - 1.0, position.y / self.element_height * -2.0 + 1.0)
    }

    pub(crate) fn allow_drag(&mut self) {
        self.needs_update = true;
    }

    pub(crate) fn begin(
        &mut self,
        id: PointerId,
        position: DVec2,
        held: HeldMouseButtons,
        controls: &mut OrbitControls,
    ) {
        self.pointers.push(ActivePointer { id, position });
        self.start(id, held, controls);
    }

    pub(crate) fn move_pointer(
        &mut self,
        id: PointerId,
        position: DVec2,
        held: HeldMouseButtons,
        controls: &mut OrbitControls,
    ) {
        let Some(pointer) = self.pointers.iter_mut().find(|pointer| pointer.id == id) else {
            return;
        };

        pointer.position = position;
        self.actions = self.actions_for(id, held);
        self.drag(controls);
    }

    pub(crate) fn end(&mut self, id: PointerId) {
        if let Some(index) = self.pointers.iter().position(|pointer| pointer.id == id) {
            self.pointers.remove(index);
        }

        self.actions = match id {
            PointerId::Mouse => DragActions::default(),
            PointerId::Finger(_) => DragActions::for_fingers(self.pointers.len()),
        };
        self.finish();
    }

    pub(crate) fn cancel(&mut self) {
        self.actions = DragActions::default();
        self.pointers.clear();
        self.finish();
    }

    fn start(&mut self, id: PointerId, held: HeldMouseButtons, controls: &mut OrbitControls) {
        let center = self.center();

        self.start_position = center;
        self.last_position = center;

        if self.pointers.len() >= 2 {
            self.pinch_distance = center.distance(self.pointers[1].position);
            self.last_position = (self.pointers[0].position + self.pointers[1].position) * 0.5;
        }

        self.actions = self.actions_for(id, held);

        if self.actions.rotate {
            controls.stop_rotating();
        }

        if self.actions.truck {
            controls.stop_trucking();
        }

        if self.actions.dolly || self.actions.pinch {
            controls.stop_dollying();
        }
    }

    fn drag(&mut self, controls: &mut OrbitControls) {
        if !self.needs_update {
            return;
        }

        self.needs_update = false;

        let center = self.center();
        let drag = self.last_position - center;

        self.last_position = center;

        if self.actions.rotate {
            controls.rotate_by_drag(drag, self.element_height);
        }

        if self.actions.dolly {
            controls.dolly_by_steps(drag.y * Self::DRAG_DOLLY_STEPS_PER_PIXEL, self.normalized(self.start_position));
        }

        if self.actions.pinch {
            let distance = center.distance(self.pointers[1].position);
            let pinch = self.pinch_distance - distance;

            self.pinch_distance = distance;
            controls.dolly_by_steps(pinch * Self::DRAG_DOLLY_STEPS_PER_PIXEL, self.normalized(self.last_position));
        }

        if self.actions.truck {
            controls.truck_by_drag(drag, self.element_height);
        }
    }

    fn finish(&mut self) {
        self.last_position = self.center();
        self.needs_update = false;
    }

    fn actions_for(&self, id: PointerId, held: HeldMouseButtons) -> DragActions {
        match id {
            PointerId::Mouse => DragActions::for_buttons(held),
            PointerId::Finger(_) => DragActions::for_fingers(self.pointers.len()),
        }
    }

    fn center(&self) -> DVec2 {
        let sum = self.pointers.iter().fold(DVec2::ZERO, |sum, pointer| sum + pointer.position);

        sum / self.pointers.len() as f64
    }
}
