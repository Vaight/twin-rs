use uuid::Uuid;

use crate::safestates::SharedState;

pub struct TaskbarWinGroup {
    pub name: String,
    pub uuid: Uuid,
    pub inst: Vec<TaskbarWinInst>,
}

pub struct TaskbarWinInst {
    pub uuid: Uuid,
}

pub struct Taskbar {
    pub tb_groups: Vec<TaskbarWinGroup>,
    pub active_uuid: Option<Uuid>,
}
impl Taskbar {
    pub fn new() -> Self {
        Self {
            tb_groups: Vec::new(),
            active_uuid: None,
        }
    }
    pub fn refresh(&mut self, state: SharedState) {
        let mut winman = state.winman.lock().unwrap();
        for g in winman.get_groups() {
            self.tb_groups.push(TaskbarWinGroup {
                name: g.1.display_name.clone(),
                uuid: g.0.clone(),
                inst: Vec::new(),
            });
        }
        for w in winman.get_windows() {
            for tbg in &mut self.tb_groups {
                if tbg.uuid == w.group_uuid {
                    tbg.inst.push(TaskbarWinInst { uuid: w.win_uuid });
                }
            }
        }
    }
}
