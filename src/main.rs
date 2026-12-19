// agave45-rpc-scan — offline scanner for the Solana Agave 4.5 RPC changes.
//
// Agave 4.5.0 (Anza, general adoption December 2026) deprecates the
// `rpc_accounts_scan` RPC methods and the `/v0/circulating-supply`
// endpoint, and changes `getFeeForMessage` so it no longer returns
// `null` for an expired blockhash or an invalid durable nonce. This
// tool scans source files for exactly those names so a codebase can
// be checked before the deprecated methods are removed in a future
// release. It reads files only: no network, no node, no wallet.
//
// Rules (from the Agave v4.5 branch CHANGELOG.md, section 4.5.0, RPC):
//   DEPRECATED_METHOD    one of the six rpc_accounts_scan methods,
//                        matched as a whole identifier
//   DEPRECATED_ENDPOINT  the literal path /v0/circulating-supply
//   CHANGED_BEHAVIOR     getFeeForMessage (advisory: its null result
//                        for expired blockhashes is gone in 4.5)
//
// Exit codes: 0 = no deprecated use found, 1 = deprecated use found,
// 2 = usage error. Advisories never change the exit code.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

const DEPRECATED_METHODS: [&str; 6] = [
    "getProgramAccounts",
    "getLargestAccounts",
    "getSupply",
    "getTokenLargestAccounts",
    "getTokenAccountsByOwner",
    "getTokenAccountsByDelegate",
];
const DEPRECATED_ENDPOINT: &str = "/v0/circulating-supply";
const CHANGED_METHOD: &str = "getFeeForMessage";

const SKIP_DIRS: [&str; 4] = [".git", "node_modules", "target", ".svn"];

#[derive(Clone, Copy, PartialEq)]
enum Rule {
    DeprecatedMethod,
    DeprecatedEndpoint,
    ChangedBehavior,
}

impl Rule {
    fn name(self) -> &'static str {
        match self {
            Rule::DeprecatedMethod => "DEPRECATED_METHOD",
            Rule::DeprecatedEndpoint => "DEPRECATED_ENDPOINT",
            Rule::ChangedBehavior => "CHANGED_BEHAVIOR",
        }
    }
    fn is_deprecated(self) -> bool {
        !matches!(self, Rule::ChangedBehavior)
    }
}

struct Finding {
    path: PathBuf,
    line: usize,
    col: usize,
    rule: Rule,
    matched: String,
    note: &'static str,
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

/// Find whole-identifier occurrences of `needle` in `line`.
/// An occurrence counts only when the bytes on both sides are not
/// identifier bytes, so `getSupplyChain` and `mygetSupply` never match
/// `getSupply`.
fn find_ident(line: &str, needle: &str) -> Vec<usize> {
    let bytes = line.as_bytes();
    let n = needle.as_bytes();
    let mut out = Vec::new();
    if n.is_empty() || bytes.len() < n.len() {
        return out;
    }
    let mut i = 0;
    while i + n.len() <= bytes.len() {
        if &bytes[i..i + n.len()] == n {
            let before_ok = i == 0 || !is_ident_byte(bytes[i - 1]);
            let after = i + n.len();
            let after_ok = after >= bytes.len() || !is_ident_byte(bytes[after]);
            if before_ok && after_ok {
                out.push(i);
            }
            i += n.len();
        } else {
            i += 1;
        }
    }
    out
}

fn scan_text(path: &Path, text: &str, findings: &mut Vec<Finding>) {
    for (ln, line) in text.lines().enumerate() {
        for m in DEPRECATED_METHODS {
            for col in find_ident(line, m) {
                findings.push(Finding {
                    path: path.to_path_buf(),
                    line: ln + 1,
                    col: col + 1,
                    rule: Rule::DeprecatedMethod,
                    matched: m.to_string(),
                    note: "rpc_accounts_scan method deprecated in Agave 4.5; still answered today, removal in a future release",
                });
            }
        }
        let mut start = 0;
        while let Some(pos) = line[start..].find(DEPRECATED_ENDPOINT) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: ln + 1,
                col: start + pos + 1,
                rule: Rule::DeprecatedEndpoint,
                matched: DEPRECATED_ENDPOINT.to_string(),
                note: "endpoint deprecated in Agave 4.5 (and already requires --full-rpc-api since 4.4.2)",
            });
            start += pos + DEPRECATED_ENDPOINT.len();
        }
        for col in find_ident(line, CHANGED_METHOD) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: ln + 1,
                col: col + 1,
                rule: Rule::ChangedBehavior,
                matched: CHANGED_METHOD.to_string(),
                note: "behavior changed in Agave 4.5: no longer returns null for an expired blockhash or invalid durable nonce; use isBlockhashValid to validate a blockhash",
            });
        }
    }
}

fn collect_files(path: &Path, out: &mut Vec<PathBuf>) {
    let md = match fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return,
    };
    if md.is_file() {
        out.push(path.to_path_buf());
        return;
    }
    if md.is_dir() {
        if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
            if SKIP_DIRS.contains(&name) {
                return;
            }
        }
        if let Ok(rd) = fs::read_dir(path) {
            let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            entries.sort();
            for e in entries {
                collect_files(&e, out);
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut json = false;
    let mut paths: Vec<PathBuf> = Vec::new();
    for a in &args {
        match a.as_str() {
            "--json" => json = true,
            "-h" | "--help" => {
                println!("usage: agave45-rpc-scan [--json] <file-or-dir>...");
                println!("exit 0: no deprecated Agave 4.5 RPC use found; 1: found; 2: usage error");
                return;
            }
            other => paths.push(PathBuf::from(other)),
        }
    }
    if paths.is_empty() {
        eprintln!("usage: agave45-rpc-scan [--json] <file-or-dir>...");
        exit(2);
    }
    let mut files = Vec::new();
    for p in &paths {
        if !p.exists() {
            eprintln!("agave45-rpc-scan: no such path: {}", p.display());
            exit(2);
        }
        collect_files(p, &mut files);
    }
    files.sort();
    files.dedup();

    let mut findings: Vec<Finding> = Vec::new();
    let mut scanned = 0usize;
    let mut skipped_binary = 0usize;
    for f in &files {
        let bytes = match fs::read(f) {
            Ok(b) => b,
            Err(_) => continue,
        };
        if bytes.contains(&0) {
            skipped_binary += 1;
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        scanned += 1;
        scan_text(f, &text, &mut findings);
    }

    let deprecated = findings.iter().filter(|x| x.rule.is_deprecated()).count();
    let advisories = findings.len() - deprecated;

    if json {
        println!("{{");
        println!("  \"files_scanned\": {},", scanned);
        println!("  \"files_skipped_binary\": {},", skipped_binary);
        println!("  \"deprecated_findings\": {},", deprecated);
        println!("  \"advisory_findings\": {},", advisories);
        println!("  \"findings\": [");
        for (i, x) in findings.iter().enumerate() {
            let comma = if i + 1 < findings.len() { "," } else { "" };
            println!(
                "    {{\"file\": \"{}\", \"line\": {}, \"col\": {}, \"rule\": \"{}\", \"match\": \"{}\", \"note\": \"{}\"}} {}",
                x.path.display(),
                x.line,
                x.col,
                x.rule.name(),
                x.matched,
                x.note,
                comma
            );
        }
        println!("  ]");
        println!("}}");
    } else {
        for x in &findings {
            println!(
                "{}:{}:{}: {} {} — {}",
                x.path.display(),
                x.line,
                x.col,
                x.rule.name(),
                x.matched,
                x.note
            );
        }
        println!(
            "agave45-rpc-scan: {} file(s) scanned, {} binary skipped, {} deprecated finding(s), {} advisory finding(s)",
            scanned, skipped_binary, deprecated, advisories
        );
    }

    if deprecated > 0 {
        exit(1);
    }
}
