use std::sync::Arc;

use reaction_lab_render::ReactionScript;

use crate::lab_conditions::LabConditions;
use crate::reaction_outcome::ReactionOutcome;
use crate::reaction_phase::ReactionPhase;
use crate::reaction_summary::ReactionSummary;
use crate::reaction_timeline::ReactionTimeline;
use crate::run_command::RunCommand;
use crate::run_event::RunEvent;
use crate::run_status::RunStatus;
use crate::run_step::RunStep;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct ReactionRun {
    pub(crate) status: RunStatus,
    pub(crate) reaction: Option<ReactionSummary>,
    pub(crate) timeline: ReactionTimeline,
    pub(crate) elapsed_seconds: f64,
    pub(crate) stepped: bool,
    pub(crate) step: RunStep,
    pub(crate) conditions: LabConditions,
    script: Option<Arc<ReactionScript>>,
    outcome: Option<ReactionOutcome>,
    committed: bool,
    entries_after_commit: Option<Vec<WorkspaceItem>>,
    resume_after_scrub: bool,
    commands: Vec<RunCommand>,
    events: Vec<RunEvent>,
}

impl ReactionRun {
    pub(crate) fn new() -> Self {
        Self {
            status: RunStatus::Idle,
            reaction: None,
            timeline: ReactionTimeline::of(ReactionTimeline::DEFAULT_RUN_SECONDS, 0.0),
            elapsed_seconds: 0.0,
            stepped: false,
            step: RunStep::Before,
            conditions: LabConditions::standard(),
            script: None,
            outcome: None,
            committed: false,
            entries_after_commit: None,
            resume_after_scrub: false,
            commands: Vec::new(),
            events: Vec::new(),
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.status != RunStatus::Idle
    }

    pub(crate) fn current_phase(&self) -> ReactionPhase {
        self.timeline.phase_at(self.elapsed_seconds)
    }

    pub(crate) fn take_commands(&mut self) -> Vec<RunCommand> {
        std::mem::take(&mut self.commands)
    }

    pub(crate) fn take_events(&mut self) -> Vec<RunEvent> {
        std::mem::take(&mut self.events)
    }

    pub(crate) fn prepare(&mut self, reaction: &ReactionSummary, conditions: LabConditions, stepped: bool) {
        self.reaction = Some(reaction.clone());
        self.conditions = conditions;
        self.timeline = ReactionTimeline::of_reaction(reaction);
        self.status = RunStatus::Preparing;
        self.elapsed_seconds = 0.0;
        self.stepped = stepped;
    }

    pub(crate) fn begin(&mut self, script: Arc<ReactionScript>, outcome: ReactionOutcome) {
        if self.status != RunStatus::Preparing {
            return;
        }

        self.script = Some(script.clone());
        self.outcome = Some(outcome);
        self.committed = false;
        self.play(script);

        if let Some(reaction) = &self.reaction {
            self.events.push(RunEvent::Started(reaction.name.clone()));
        }
    }

    pub(crate) fn fail(&mut self) {
        if self.status == RunStatus::Preparing {
            self.reset();
            self.events.push(RunEvent::Failed);
        }
    }

    pub(crate) fn toggle_pause(&mut self) {
        match self.status {
            RunStatus::Playing => self.pause(),
            RunStatus::Paused => self.resume(),
            _ => {}
        }
    }

    pub(crate) fn pause(&mut self) {
        if self.status == RunStatus::Playing {
            self.commands.push(RunCommand::Pause);
            self.status = RunStatus::Paused;
        }
    }

    pub(crate) fn resume(&mut self) {
        if self.status == RunStatus::Paused {
            self.commands.push(RunCommand::Resume);
            self.status = RunStatus::Playing;
        }
    }

    pub(crate) fn restart(&mut self) {
        self.seek(0.0);
        self.resume();
    }

    pub(crate) fn seek(&mut self, seconds: f64) {
        if self.script.is_none() {
            return;
        }

        self.commands.push(RunCommand::Seek(seconds));
        self.elapsed_seconds = seconds.clamp(0.0, self.timeline.duration_seconds);

        if self.status == RunStatus::Finished && seconds < self.timeline.duration_seconds {
            self.status = RunStatus::Paused;
        }
    }

    pub(crate) fn begin_scrub(&mut self) {
        self.resume_after_scrub = self.status == RunStatus::Playing;
        self.pause();
    }

    pub(crate) fn end_scrub(&mut self) {
        if self.resume_after_scrub {
            self.resume_after_scrub = false;
            self.resume();
        }
    }

    pub(crate) fn step_to(&mut self, step: RunStep) {
        self.step = step;

        let Some(script) = self.script.clone() else {
            return;
        };

        match step {
            RunStep::Before => self.seek(0.0),
            RunStep::During => self.seek(script.phases.release_seconds(script.duration_seconds)),
            RunStep::After => self.seek(self.timeline.duration_seconds),
        }
    }

    pub(crate) fn replay(&mut self) {
        if self.status == RunStatus::Finished
            && let Some(script) = self.script.clone()
        {
            self.play(script);
        }
    }

    pub(crate) fn stop(&mut self) {
        if self.status == RunStatus::Idle {
            return;
        }

        self.commands.push(RunCommand::Stop);
        self.reset();
    }

    pub(crate) fn tick(&mut self, elapsed_seconds: f64) -> bool {
        if matches!(self.status, RunStatus::Playing | RunStatus::Paused) && elapsed_seconds != self.elapsed_seconds {
            self.elapsed_seconds = elapsed_seconds;

            return true;
        }

        false
    }

    pub(crate) fn mark_finished(&mut self) -> Option<ReactionOutcome> {
        if matches!(self.status, RunStatus::Idle | RunStatus::Preparing) {
            return None;
        }

        self.status = RunStatus::Finished;
        self.elapsed_seconds = self.timeline.duration_seconds;

        if self.committed {
            return None;
        }

        let outcome = self.outcome.clone()?;
        let reaction = self.reaction.as_ref()?;

        self.committed = true;
        self.events.push(RunEvent::Finished(reaction.name.clone()));

        Some(outcome)
    }

    pub(crate) fn remember_committed(&mut self, entries: Vec<WorkspaceItem>) {
        self.entries_after_commit = Some(entries);
    }

    pub(crate) fn bench_changed(&mut self, entries: &[WorkspaceItem]) {
        if self.status != RunStatus::Idle && self.entries_after_commit.as_deref() != Some(entries) {
            self.stop();
        }
    }

    fn play(&mut self, script: Arc<ReactionScript>) {
        self.commands.push(RunCommand::Start(script));
        self.elapsed_seconds = 0.0;

        if self.stepped {
            self.commands.push(RunCommand::Pause);
            self.step = RunStep::Before;
            self.status = RunStatus::Paused;
        } else {
            self.status = RunStatus::Playing;
        }
    }

    fn reset(&mut self) {
        self.status = RunStatus::Idle;
        self.reaction = None;
        self.elapsed_seconds = 0.0;
        self.step = RunStep::Before;
        self.script = None;
        self.outcome = None;
        self.committed = false;
        self.entries_after_commit = None;
        self.resume_after_scrub = false;
    }
}
