//! The module page: the Magisk modules the data partition keeps, what each
//! says of itself, and whether it stands as on.

use super::*;

/// A Magisk module under `/data/adb/modules`, as the module page reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleRow {
    /// The directory it keeps its files in, which is the name it is known by
    /// on the phone.
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    /// What the module says of itself in its `module.prop`.
    pub description: String,
    /// Whether the module stands as on: its `disable` file is what says
    /// otherwise.
    pub enabled: bool,
    /// Whether an update for it waits in `modules_update`, which goes in with
    /// the next start.
    pub staged: bool,
}

impl App {
    /// The modules the data partition keeps, or why there are none.
    pub fn set_modules(&mut self, modules: Result<Vec<ModuleRow>, String>) {
        self.state.modules = modules;
        self.refresh();
    }

    /// The module the detail page showed was taken away, or why it was not.
    pub fn module_removed(&mut self, outcome: Result<(), String>, now: u64) {
        match outcome {
            Ok(()) => {
                self.state.module_failure = None;
                // The page it was on is about a module that is gone: back to
                // the list, which the caller has already read again.
                self.leave(true);
                while matches!(self.screen(), Screen::ModuleDetail) {
                    self.stack.pop();
                }
                self.settle_page();
                let l = self.state.lang;
                self.say(l.pick(texts::modules::MODULE_DELETED), now);
            }
            Err(why) => self.state.module_failure = Some(why),
        }
    }

    /// The switch the page threw was thrown or was not, and why not.
    pub fn module_toggled(&mut self, outcome: Result<(), String>, now: u64) {
        match outcome {
            Ok(()) => {
                self.state.module_failure = None;
                self.refresh();
            }
            Err(why) => {
                // A switch that did not take is said where the page shows it,
                // and the page keeps the module as it stands: the next read of
                // the list would say the same, so it is not read again here.
                self.state.module_failure = Some(why);
                let l = self.state.lang;
                self.say(l.pick(texts::modules::FAILED), now);
                self.refresh();
            }
        }
    }
}
