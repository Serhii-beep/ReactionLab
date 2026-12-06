use std::sync::mpsc::Receiver;

use velopack::{UpdateCheck, UpdateManager};
use winit::event_loop::EventLoopProxy;

use crate::app_event::AppEvent;
use crate::update_command::UpdateCommand;
use crate::update_offer::UpdateOffer;
use crate::update_reply::UpdateReply;

pub(crate) struct UpdateWorker {
    proxy: EventLoopProxy<AppEvent>,
    manager: UpdateManager,
}

impl UpdateWorker {
    pub(crate) fn new(proxy: EventLoopProxy<AppEvent>, manager: UpdateManager) -> Self {
        Self { proxy, manager }
    }

    pub(crate) fn run(self, commands: &Receiver<UpdateCommand>) {
        while let Ok(command) = commands.recv() {
            let reply = match command {
                UpdateCommand::Check => UpdateReply::Checked(self.check()),
                UpdateCommand::Download(info) => UpdateReply::Downloaded(
                    self.manager.download_updates(&info, None).map_err(|error| error.to_string()),
                ),
                UpdateCommand::Apply(asset) => UpdateReply::Applying(
                    self.manager
                        .wait_exit_then_apply_updates(&*asset, false, true, Vec::<String>::new())
                        .map_err(|error| error.to_string()),
                ),
            };

            if self.proxy.send_event(AppEvent::Update(reply)).is_err() {
                return;
            }
        }
    }

    fn check(&self) -> Result<Option<UpdateOffer>, String> {
        match self.manager.check_for_updates() {
            Ok(UpdateCheck::UpdateAvailable(info)) => Ok(Some(UpdateOffer::of(*info))),
            Ok(UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }
}
