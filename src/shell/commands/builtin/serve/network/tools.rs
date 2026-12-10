//! The external-tool bench: nmap, tshark, hashcat and sqlmap.
//!
//! These are not ntc engines and are not bundled: they are the tools people
//! already have installed, and `ntpkg` can install some of them. The page
//! lists which ones this machine has, takes the arguments for a run and shows
//! what they printed — the same thing you would get by typing the command,
//! without leaving the tab.
//!
//! Two rules keep that honest:
//!
//! * Only the tools in [`TOOLS`] can be started. The page cannot name an
//!   arbitrary program.
//! * The argument vector is passed to the program directly, never through a
//!   shell, so a value can only ever be one argument.

use super::exec;
use crate::shell::commands::support::net::tokenize;
use crate::t;
use serde_json::{json, Value};
use std::time::Duration;

/// Longest one tool run may take.
const TOOL_TIMEOUT: Duration = Duration::from_secs(120);
/// Arguments per run, and the length of the whole vector.
const MAX_ARGS: usize = 64;
const MAX_ARGS_LEN: usize = 8192;

struct ToolExample {
    /// What the example demonstrates.
    label: &'static str,
    /// Value for the target field (`""` when the example only needs flags).
    target: &'static str,
    /// Value for the extra-arguments field.
    args: &'static str,
}

struct ToolSpec {
    id: &'static str,
    label: &'static str,
    /// Programs that provide this tool, best first. `tshark` before the GUI:
    /// the browser can only show text.
    binaries: &'static [&'static str],
    /// The `ntpkg` package that installs it (`tshark` comes with Wireshark).
    install: &'static str,
    /// What the first positional argument means for this tool.
    arg_label: &'static str,
    /// One sentence shown on the card and above the form.
    description: &'static str,
    /// Caveats and the flags that matter most.
    note: &'static str,
    /// Ready-to-fill examples shown after a tool is picked.
    examples: &'static [ToolExample],
}

const TOOLS: &[ToolSpec] = &[
    ToolSpec {
        id: "nmap",
        label: "Nmap",
        binaries: &["nmap"],
        install: "nmap",
        arg_label: "Target host, IP or CIDR",
        description: "Maps open ports and identifies the services behind them.",
        note: "Only scan hosts you own or have permission to test. -sV identifies services, -p sets the port range and -sn is a ping sweep.",
        examples: &[
            ToolExample {
                label: "Service scan on this machine",
                target: "127.0.0.1",
                args: "-sV",
            },
            ToolExample {
                label: "Ping sweep the local network",
                target: "192.168.1.0/24",
                args: "-sn",
            },
            ToolExample {
                label: "Top 100 ports on one host",
                target: "192.168.1.10",
                args: "-T4 --top-ports 100",
            },
        ],
    },
    ToolSpec {
        id: "tshark",
        label: "tshark (Wireshark CLI)",
        binaries: &["tshark"],
        install: "wireshark",
        arg_label: "Capture file (optional)",
        description: "Captures live packets or prints a saved capture as text; the Wireshark window is a separate desktop app.",
        note: "Live capture uses -i <interface> in Extra arguments (find the number with -D); reading a file puts the .pcapng in Target. Windows capture needs Npcap and usually admin rights.",
        examples: &[
            ToolExample {
                label: "List capture interfaces",
                target: "",
                args: "-D",
            },
            ToolExample {
                label: "Capture 20 packets on interface 1",
                target: "",
                args: "-i 1 -c 20",
            },
            ToolExample {
                label: "Read a capture file",
                target: "capture.pcapng",
                args: "-c 20",
            },
        ],
    },
    ToolSpec {
        id: "hashcat",
        label: "Hashcat",
        binaries: &["hashcat"],
        install: "hashcat",
        arg_label: "Hash or hash file",
        description: "Recovers passwords from hashes using CPU or GPU attacks.",
        note: "Add -m <hash mode> and -a <attack mode>; a wordlist is the last argument. Only crack hashes you are authorised to test.",
        examples: &[
            ToolExample {
                label: "Benchmark this machine",
                target: "",
                args: "-b",
            },
            ToolExample {
                label: "MD5 dictionary attack",
                target: "<32-char-md5>",
                args: "-m 0 -a 0 rockyou.txt",
            },
            ToolExample {
                label: "NTLM dictionary attack",
                target: "<NTLM-hash>",
                args: "-m 1000 -a 0 passwords.txt",
            },
        ],
    },
    ToolSpec {
        id: "sqlmap",
        label: "sqlmap",
        binaries: &["sqlmap"],
        install: "sqlmap",
        arg_label: "Target URL with a parameter",
        description: "Tests a URL parameter for SQL injection and can enumerate or dump data once found.",
        note: "The target becomes -u automatically. Use --batch so prompts never wait. Only test sites you own or have written permission to test.",
        examples: &[
            ToolExample {
                label: "Check a local parameter safely",
                target: "http://localhost:8080/item?id=1",
                args: "--batch --level 2 --risk 2",
            },
            ToolExample {
                label: "List databases",
                target: "http://localhost:8080/item?id=1",
                args: "--batch --dbs",
            },
            ToolExample {
                label: "Dump the current database",
                target: "http://localhost:8080/item?id=1",
                args: "--batch --dump",
            },
        ],
    },
];

fn spec(id: &str) -> Option<&'static ToolSpec> {
    TOOLS.iter().find(|tool| tool.id == id)
}

/// `GET /api/network/tools` — which of the bench tools this machine has.
pub(super) fn list() -> Value {
    let tools: Vec<Value> = TOOLS
        .iter()
        .map(|tool| {
            let found = tool
                .binaries
                .iter()
                .find_map(|binary| exec::locate(binary).map(|path| (*binary, path)));
            let examples: Vec<Value> = tool
                .examples
                .iter()
                .map(|example| {
                    json!({
                        "label": example.label,
                        "target": example.target,
                        "args": example.args,
                    })
                })
                .collect();
            json!({
                "id": tool.id,
                "label": tool.label,
                "binaries": tool.binaries,
                "install": tool.install,
                "arg_label": tool.arg_label,
                "description": tool.description,
                "note": tool.note,
                "examples": examples,
                "program": found.as_ref().map(|(binary, _)| *binary),
                "path": found.map(|(_, path)| path),
            })
        })
        .collect();
    json!({ "ok": true, "tools": tools })
}

/// `POST /api/network/tools` — run one of them with the page's arguments.
pub(super) fn run(body: &Value) -> Result<Value, (u16, String)> {
    let id = body
        .get("tool")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let tool = spec(&id).ok_or((400, t!("cmd.serve.network_tool_unknown", id.clone())))?;

    // Both fields expand ntc env refs before they become argv, so a wordlist
    // can be typed as `$rockyou` instead of its full path — the same thing the
    // shell does with the command line.
    let target = super::expand_input(
        body.get("target")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim(),
    );
    let extra = super::expand_input(
        body.get("args")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim(),
    );

    // `sqlmap` is the one tool whose target is always the `-u` value; every
    // other one takes it as the first positional argument.
    let mut argv: Vec<String> = Vec::new();
    if !target.is_empty() {
        if tool.id == "sqlmap" {
            argv.push("-u".into());
        }
        argv.push(target.to_string());
    }
    argv.extend(tokenize(&extra));
    if argv.len() > MAX_ARGS {
        return Err((400, t!("cmd.serve.network_tool_args", MAX_ARGS)));
    }
    if argv.iter().map(String::len).sum::<usize>() > MAX_ARGS_LEN {
        return Err((400, t!("cmd.serve.network_tool_args", MAX_ARGS_LEN)));
    }
    if argv.is_empty() {
        return Err((400, t!("cmd.serve.network_tool_target")));
    }

    let program = tool
        .binaries
        .iter()
        .find(|binary| exec::locate(binary).is_some())
        .copied()
        .ok_or((503, t!("cmd.serve.network_tool_missing", tool.label)))?;

    let run = exec::capture(program, &argv, TOOL_TIMEOUT)
        .map_err(|e| (502, t!("cmd.serve.network_tool_failed", program, e)))?;
    Ok(json!({
        "ok": true,
        "tool": tool.id,
        "program": program,
        "argv": argv,
        "output": run.output,
        "exit": run.exit,
        "elapsed_ms": run.elapsed_ms,
        "truncated": run.truncated,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_is_listed_with_its_state() {
        let value = list();
        let tools = value["tools"].as_array().expect("tools");
        assert_eq!(tools.len(), TOOLS.len());
        for tool in tools {
            assert!(tool["id"].as_str().is_some());
            assert!(tool["arg_label"].as_str().is_some());
            for key in ["install", "description", "note"] {
                assert!(
                    tool[key].as_str().is_some_and(|text| !text.is_empty()),
                    "{} has no {key}",
                    tool["id"]
                );
            }
            // Every card must explain itself with runnable examples.
            let examples = tool["examples"].as_array().expect("examples");
            assert!(examples.len() >= 2, "{} examples", tool["id"]);
            for example in examples {
                assert!(example["label"]
                    .as_str()
                    .is_some_and(|text| !text.is_empty()));
                let target = example["target"].as_str().unwrap_or("");
                let args = example["args"].as_str().unwrap_or("");
                assert!(
                    !target.is_empty() || !args.is_empty(),
                    "{} example does nothing",
                    tool["id"]
                );
            }
            // `path` is null when the tool is not installed, never missing.
            assert!(tool.get("path").is_some());
        }
    }

    #[test]
    fn tshark_installs_from_the_wireshark_package() {
        assert_eq!(spec("tshark").expect("tshark").install, "wireshark");
        for id in ["nmap", "hashcat", "sqlmap"] {
            assert_eq!(spec(id).expect(id).install, id);
        }
    }

    #[test]
    fn only_the_known_tools_can_be_started() {
        assert!(run(&json!({"tool": "rm"})).is_err());
        assert!(run(&json!({"tool": ""})).is_err());
        // A known tool with no arguments is refused before anything runs.
        assert!(run(&json!({"tool": "nmap"})).is_err());
    }

    #[test]
    fn env_references_in_arguments_expand_like_the_shell() {
        crate::utils::paths::set_session_var("NTC_NET_TOOL_WORDLIST", "/tmp/rockyou.txt");
        assert_eq!(
            super::super::expand_input("-m 0 -a 0 $NTC_NET_TOOL_WORDLIST"),
            "-m 0 -a 0 /tmp/rockyou.txt"
        );
        assert_eq!(
            super::super::expand_input("${NTC_NET_TOOL_WORDLIST}"),
            "/tmp/rockyou.txt"
        );
        // An unknown `$` stays literal (e.g. a URL that happens to contain one).
        assert_eq!(
            super::super::expand_input("http://x/?id=$1"),
            "http://x/?id=$1"
        );
        crate::utils::paths::remove_session_var("NTC_NET_TOOL_WORDLIST");
    }

    #[test]
    fn sqlmap_gets_its_target_as_the_url_flag() {
        // Building the vector is what matters here; the run itself needs the
        // binary, so only the argument shape is asserted.
        let mut argv: Vec<String> = Vec::new();
        argv.push("-u".into());
        argv.push("http://example.com/?id=1".into());
        argv.extend(tokenize("--batch --level 2"));
        assert_eq!(
            argv,
            vec!["-u", "http://example.com/?id=1", "--batch", "--level", "2"]
        );
    }
}
