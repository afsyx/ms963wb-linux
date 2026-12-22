// SPDX-License-Identifier: AGPL-3.0-only
//! Testler için kayıt tutan sahte taşıyıcı.

use std::collections::VecDeque;

use crate::Transport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    SendFeature(Vec<u8>),
    SendOutput(Vec<u8>),
    GetFeature(u8, usize),
    Sleep(u32),
}

#[derive(Default)]
pub struct MockTransport {
    pub calls: Vec<Call>,
    pub replies: VecDeque<Result<Vec<u8>, String>>,
    /// (1'den başlayan gönderim sırası, hata metni)
    pub fail_send: Option<(usize, String)>,
    sends: usize,
}

impl MockTransport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reply(&mut self, bytes: &[u8]) {
        self.replies.push_back(Ok(bytes.to_vec()));
    }

    pub fn reply_err(&mut self, msg: &str) {
        self.replies.push_back(Err(msg.to_string()));
    }

    pub fn sleeps(&self) -> Vec<u32> {
        self.calls
            .iter()
            .filter_map(|c| match c {
                Call::Sleep(ms) => Some(*ms),
                _ => None,
            })
            .collect()
    }

    pub fn sends(&self) -> Vec<Call> {
        self.calls
            .iter()
            .filter(|c| matches!(c, Call::SendFeature(_) | Call::SendOutput(_)))
            .cloned()
            .collect()
    }

    fn on_send(&mut self) -> Result<(), String> {
        self.sends += 1;
        if let Some((n, msg)) = &self.fail_send {
            if *n == self.sends {
                return Err(msg.clone());
            }
        }
        Ok(())
    }
}

impl Transport for MockTransport {
    fn send_feature(&mut self, report: &[u8]) -> Result<(), String> {
        self.calls.push(Call::SendFeature(report.to_vec()));
        self.on_send()
    }

    fn send_output(&mut self, report: &[u8]) -> Result<(), String> {
        self.calls.push(Call::SendOutput(report.to_vec()));
        self.on_send()
    }

    fn get_feature(&mut self, report_id: u8, len: usize) -> Result<Vec<u8>, String> {
        self.calls.push(Call::GetFeature(report_id, len));
        self.replies
            .pop_front()
            .unwrap_or_else(|| Err("no reply queued".to_string()))
    }

    fn sleep_ms(&mut self, ms: u32) {
        self.calls.push(Call::Sleep(ms));
    }
}
