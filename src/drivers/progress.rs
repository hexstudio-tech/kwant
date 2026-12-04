//! Whether a turn's tool calls still bring anything new. A small model can go round in circles: the
//! same search in other words, the same file again. A call that fails the same way is stopped by
//! [`crate::mcp::repeat_guard`]; this looks at whole steps, also of calls that work.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, time::Duration};

/// Steps in a row with nothing new after which the model is told.
pub const WARN_AFTER: u32 = 3;
/// And after which its tools are taken away, so it says what it has.
pub const STOP_AFTER: u32 = 6;
/// A step this long waited for something (a build, a download), which is no circle.
const WAITED: Duration = Duration::from_secs(10);

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Working,
    Warn,
    Stop,
}

#[derive(Default)]
pub struct Progress {
    seen: HashSet<[u8; 32]>,
    news: bool,
    idle: u32,
}

impl Progress {
    /// One call of the step. A lookup is new when its result is, however it was asked: its own words
    /// are left out, as many tools repeat them ("No tool matches \"calendar\""). A call that can
    /// change something is also new when its arguments are ("Saved." for another file).
    pub fn call(&mut self, tool: &str, arguments: &str, reads: bool, result: &str) {
        let asked = serde_json::from_str::<Value>(arguments).unwrap_or_else(|_| Value::String(arguments.to_string()));
        let mut result = result.trim().to_string();
        let mut h = Sha256::new();
        h.update(tool.as_bytes());
        h.update([0u8]);
        if reads {
            for word in asked.as_object().into_iter().flat_map(|o| o.values()).filter_map(Value::as_str).filter(|w| w.len() > 2) {
                result = result.replace(word, "");
            }
        } else {
            h.update(asked.to_string().as_bytes());
            h.update([0u8]);
        }
        h.update(result.as_bytes());
        self.news |= self.seen.insert(h.finalize().into());
    }

    /// The step is over.
    pub fn step(&mut self, took: Duration) -> Verdict {
        if std::mem::take(&mut self.news) {
            self.idle = 0;
        } else if took < WAITED {
            self.idle += 1;
            if self.idle == WARN_AFTER {
                return Verdict::Warn;
            }
        }
        if self.idle >= STOP_AFTER { Verdict::Stop } else { Verdict::Working }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The verdicts of steps of one call each.
    fn steps(calls: &[(&str, &str, bool, &str)], took: Duration) -> Vec<Verdict> {
        let mut p = Progress::default();
        calls
            .iter()
            .map(|(tool, args, reads, result)| {
                p.call(tool, args, *reads, result);
                p.step(took)
            })
            .collect()
    }

    #[test]
    fn a_circle_is_told_and_then_stopped() {
        use Verdict::*;
        let queries: Vec<String> = (0..7).map(|i| format!(r#"{{"query": "coffee {i}"}}"#)).collect();
        // Also when the tool repeats the question
        for says in [|_| "No matching messages.".to_string(), |i: usize| format!("Nothing for \"coffee {i}\".")] as [fn(usize) -> String; 2] {
            let results: Vec<String> = (0..7).map(says).collect();
            let search: Vec<_> = queries.iter().zip(&results).map(|(q, r)| ("search", q.as_str(), true, r.as_str())).collect();
            assert_eq!(steps(&search, Duration::ZERO), [Working, Working, Working, Warn, Working, Working, Stop]);
        }
        // The same edit again and again, with its keys in another order
        let edit = [r#"{"a": 1, "b": 2}"#, r#"{"b": 2, "a": 1}"#, r#"{"a":1,"b":2}"#, r#"{"a": 1, "b": 2}"#].map(|a| ("edit", a, false, "Saved."));
        assert_eq!(steps(&edit, Duration::ZERO).last(), Some(&Warn));
    }

    #[test]
    fn work_and_waiting_are_not_circles() {
        let files: Vec<String> = (0..20).map(|i| format!(r#"{{"path": "{i}.md"}}"#)).collect();
        let writes: Vec<_> = files.iter().map(|f| ("write", f.as_str(), false, "Saved.")).collect();
        assert!(steps(&writes, Duration::ZERO).iter().all(|v| *v == Verdict::Working));
        let reads: Vec<_> = files.iter().map(|f| ("read", "{}", true, f.as_str())).collect();
        assert!(steps(&reads, Duration::ZERO).iter().all(|v| *v == Verdict::Working));
        let wait = [("build_status", "{}", true, "running"); 20];
        assert!(steps(&wait, WAITED).iter().all(|v| *v == Verdict::Working));
        // Something new starts the count again
        let mut p = Progress::default();
        for i in 0..40 {
            p.call("look", "{}", true, if i % 3 == 0 { files[i / 3].as_str() } else { "same" });
            assert_eq!(p.step(Duration::ZERO), Verdict::Working, "{i}");
        }
    }
}
