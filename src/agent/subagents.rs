use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;

use chrono::Utc;
use uuid::Uuid;

use crate::types::{
    AgentEvent, ChatMessage, ProviderConfig, Role, SubagentRecord, SubagentState,
};

#[derive(Clone, Default)]
pub struct SubagentManager {
    records: Arc<Mutex<Vec<SubagentRecord>>>,
    killed: Arc<Mutex<HashMap<String, bool>>>,
}

impl SubagentManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> Vec<SubagentRecord> {
        self.records.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn load_records(&self, items: Vec<SubagentRecord>) {
        if let Ok(mut g) = self.records.lock() {
            *g = items;
        }
    }

    pub fn invoke(
        &self,
        role: String,
        prompt: String,
        config: ProviderConfig,
        workspace: String,
        ui_tx: Sender<AgentEvent>,
    ) -> String {
        let id = Uuid::new_v4().to_string()[..8].to_string();
        let rec = SubagentRecord {
            id: id.clone(),
            role: role.clone(),
            prompt: prompt.clone(),
            model: config.model.clone(),
            state: SubagentState::Running,
            output: String::new(),
            messages: vec![format!("[task] {prompt}")],
            started_at: Utc::now(),
            finished_at: None,
        };
        if let Ok(mut list) = self.records.lock() {
            list.insert(0, rec.clone());
        }
        let _ = ui_tx.send(AgentEvent::SubagentUpdated(rec));

        let records = self.records.clone();
        let killed = self.killed.clone();
        let sid = id.clone();

        thread::spawn(move || {
            let system = format!(
                "You are a focused subagent with role '{role}' working in '{workspace}'. \
                 Answer concisely with concrete facts and recommendations."
            );
            let res = crate::provider::single_shot_text(&config, &system, &prompt);
            let is_killed = killed
                .lock()
                .ok()
                .and_then(|m| m.get(&sid).copied())
                .unwrap_or(false);

            let updated = {
                let Ok(mut list) = records.lock() else { return };
                if let Some(item) = list.iter_mut().find(|r| r.id == sid) {
                    if is_killed {
                        item.state = SubagentState::Killed;
                    } else {
                        match res {
                            Ok(text) => {
                                item.state = SubagentState::Completed;
                                item.output = text.clone();
                                item.messages.push(format!("[reply] {text}"));
                            }
                            Err(err) => {
                                item.state = SubagentState::Failed;
                                item.output = err.clone();
                                item.messages.push(format!("[error] {err}"));
                            }
                        }
                    }
                    item.finished_at = Some(Utc::now());
                    Some(item.clone())
                } else {
                    None
                }
            };
            if let Some(u) = updated {
                let _ = ui_tx.send(AgentEvent::SubagentUpdated(u));
            }
        });

        id
    }

    pub fn send_message(
        &self,
        id: &str,
        message: String,
        config: ProviderConfig,
        workspace: String,
        ui_tx: Sender<AgentEvent>,
    ) -> Result<(), String> {
        let context = {
            let mut list = self.records.lock().map_err(|_| "lock poisoned")?;
            let item = list
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or_else(|| format!("Subagente '{id}' no encontrado"))?;
            item.state = SubagentState::Running;
            item.messages.push(format!("[msg] {message}"));
            let _ = ui_tx.send(AgentEvent::SubagentUpdated(item.clone()));
            item.messages.join("\n")
        };

        let records = self.records.clone();
        let sid = id.to_string();
        thread::spawn(move || {
            let sys = format!("Continue your work as subagent '{sid}' in '{workspace}'.");
            let res = crate::provider::single_shot_text(&config, &sys, &context);
            if let Ok(mut list) = records.lock() {
                if let Some(item) = list.iter_mut().find(|r| r.id == sid) {
                    match res {
                        Ok(txt) => {
                            item.state = SubagentState::Completed;
                            item.output = txt.clone();
                            item.messages.push(format!("[reply] {txt}"));
                        }
                        Err(e) => {
                            item.state = SubagentState::Failed;
                            item.output = e.clone();
                        }
                    }
                    item.finished_at = Some(Utc::now());
                    let _ = ui_tx.send(AgentEvent::SubagentUpdated(item.clone()));
                }
            }
        });
        Ok(())
    }

    pub fn kill(&self, id: &str, ui_tx: Option<&Sender<AgentEvent>>) {
        if let Ok(mut m) = self.killed.lock() {
            m.insert(id.to_string(), true);
        }
        if let Ok(mut list) = self.records.lock() {
            if let Some(item) = list.iter_mut().find(|r| r.id == id) {
                item.state = SubagentState::Killed;
                item.finished_at = Some(Utc::now());
                if let Some(tx) = ui_tx {
                    let _ = tx.send(AgentEvent::SubagentUpdated(item.clone()));
                }
            }
        }
    }

    pub fn kill_all(&self, ui_tx: Option<&Sender<AgentEvent>>) {
        let ids: Vec<String> = self.list().into_iter().map(|r| r.id).collect();
        for id in ids {
            self.kill(&id, ui_tx);
        }
    }
}

#[allow(dead_code)]
pub fn summarize_subagent_for_chat(rec: &SubagentRecord) -> ChatMessage {
    ChatMessage::new(
        Role::Assistant,
        format!(
            "**Subagente `{}` ({}) — {}**\n{}",
            rec.role,
            rec.id,
            rec.state.label(),
            rec.output
        ),
    )
}
