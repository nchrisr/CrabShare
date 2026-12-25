use tracing::{Level, Subscriber};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// This crate's name, which starts the target of every line it logs.
const OWN_CRATE: &str = env!("CARGO_CRATE_NAME");

/// Starts logging to stdout, at the level in `RUST_LOG` or info if that isn't set.
/// `RUST_LOG` below info affects CrabShare's own lines only.
pub fn init() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    capped_subscriber(env_filter, std::io::stdout).init();
}

/// Logs a line only when both `env_filter` and `may_log` allow it.
fn capped_subscriber<W>(env_filter: EnvFilter, writer: W) -> impl Subscriber + Send + Sync
where
    W: for<'writer> MakeWriter<'writer> + Send + Sync + 'static,
{
    // A separate filter, not directives added to `env_filter`: there, a more specific
    // `RUST_LOG` such as `tungstenite::protocol=trace` would win.
    let cap = filter_fn(|metadata| may_log(metadata.target(), metadata.level()));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_writer(writer)
        .finish()
        .with(cap)
}

/// Whether a line may be logged at all. Libraries stop at info, because their debug
/// and trace lines can hold client data: SDP, close reasons, addresses (D9).
fn may_log(target: &str, level: &Level) -> bool {
    // In tracing, a more detailed level is the greater one: TRACE > DEBUG > INFO.
    if *level <= Level::INFO {
        return true;
    }
    match target.strip_prefix(OWN_CRATE) {
        Some(rest) => rest.is_empty() || rest.starts_with("::"),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};
    use std::sync::{Arc, Mutex};

    use tungstenite::protocol::{Role, WebSocket};

    use super::*;

    /// The most a person can ask for, naming the leaking module directly.
    const LOUDEST_RUST_LOG: &str = "trace,tungstenite::protocol=trace";

    /// A log destination the test can read back.
    #[derive(Clone, Default)]
    struct LogBuffer(Arc<Mutex<Vec<u8>>>);

    impl Write for LogBuffer {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl LogBuffer {
        /// The debug and trace lines logged so far.
        fn detailed_lines(&self) -> Vec<String> {
            let bytes = self.0.lock().unwrap().clone();
            let text = String::from_utf8(bytes).unwrap();
            let mut lines = Vec::new();
            for line in text.lines() {
                if line.contains("DEBUG") || line.contains("TRACE") {
                    lines.push(line.to_string());
                }
            }
            lines
        }
    }

    /// Has the real tungstenite read a text message and a close frame with a reason.
    fn receive_message_and_close() {
        let mut incoming = vec![0x81, 5];
        incoming.extend(b"v=0 x");
        // Close code 1000 is 0x03E8.
        incoming.extend([0x88, 5, 0x03, 0xE8]);
        incoming.extend(b"bye");

        let mut socket = WebSocket::from_raw_socket(Cursor::new(incoming), Role::Client, None);
        assert_eq!(socket.read().unwrap().into_text().unwrap(), "v=0 x");
        assert!(socket.read().unwrap().is_close());
    }

    #[test]
    fn own_lines_may_go_below_info() {
        for level in [Level::INFO, Level::DEBUG, Level::TRACE] {
            assert!(may_log("crabshare", &level));
            assert!(may_log("crabshare::peer", &level));
        }
    }

    #[test]
    fn library_lines_stop_at_info() {
        for target in ["tungstenite::protocol", "axum::serve", "crabshare_other"] {
            for level in [Level::ERROR, Level::WARN, Level::INFO] {
                assert!(may_log(target, &level), "{target} at {level}");
            }
            for level in [Level::DEBUG, Level::TRACE] {
                assert!(!may_log(target, &level), "{target} at {level}");
            }
        }
    }

    /// One test, not two: the bridge from the `log` crate, which tungstenite uses, is
    /// set up once per process, and two tests in parallel could race on it.
    #[test]
    fn rust_log_cannot_turn_on_library_details() {
        // Control: without the cap, tungstenite's lines do reach the log.
        let uncapped_buffer = LogBuffer::default();
        let writer = uncapped_buffer.clone();
        let uncapped = tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::new(LOUDEST_RUST_LOG))
            .with_writer(move || writer.clone())
            .finish();
        // `set_default` also installs the bridge.
        let guard = uncapped.set_default();
        receive_message_and_close();
        drop(guard);

        let lines = uncapped_buffer.detailed_lines();
        assert!(lines.iter().any(|line| line.contains("tungstenite")));

        // The same traffic with the cap: only our own line is left.
        let capped_buffer = LogBuffer::default();
        let writer = capped_buffer.clone();
        let capped = capped_subscriber(EnvFilter::new(LOUDEST_RUST_LOG), move || writer.clone());
        let guard = capped.set_default();
        tracing::debug!("our own line");
        receive_message_and_close();
        drop(guard);

        let lines = capped_buffer.detailed_lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].contains("our own line"));
    }
}
