mod syntax;
use anyhow::{ensure, Result};
use clap::Parser;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};
#[derive(Parser)]
#[command(version, about = "Rank source outlines under a cl100k token ceiling")]
struct Args {
    #[arg(default_value = ".")]
    root: PathBuf,
    #[arg(long, default_value_t = 4000)]
    budget: usize,
    #[arg(long)]
    cache: Option<PathBuf>,
    #[arg(long)]
    graph: Option<PathBuf>,
    #[arg(long)]
    focus: Option<String>,
}
fn words(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}
fn pack(enc: &tiktoken_rs::CoreBPE, items: Vec<String>, limit: usize) -> String {
    let mut out = String::new();
    let mut left = limit;
    for item in items {
        let len = enc.encode_ordinary(&item).len();
        if len <= left {
            left -= len;
            out.push_str(&item)
        }
        if left < 4 {
            break;
        }
    }
    while enc.encode_ordinary(&out).len() > limit {
        out.truncate(out.trim_end().rfind('\n').map_or(0, |i| i + 1))
    }
    out
}
fn main() -> Result<()> {
    let a = Args::parse();
    ensure!(a.root.is_dir(), "expected a source directory");
    let mut cache: BTreeMap<String, String> = match &a.cache {
        Some(p) if p.exists() => serde_json::from_slice(&fs::read(p)?)?,
        _ => BTreeMap::new(),
    };
    let mut used = BTreeSet::new();
    let mut hits = 0;
    let mut docs = BTreeMap::new();
    let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let walk = ignore::WalkBuilder::new(&a.root)
        .require_git(false)
        .max_filesize(Some(2_000_000))
        .filter_entry(|e| {
            !matches!(
                e.file_name().to_str(),
                Some("node_modules" | "vendor" | "target" | "dist" | "build" | "__pycache__")
            )
        })
        .build();
    for e in walk {
        let e = e?;
        if !e.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let p = e.path();
        let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
        if !matches!(ext, "rs" | "py" | "ts" | "tsx" | "js" | "jsx" | "mjs") {
            continue;
        }
        let rel = p
            .strip_prefix(&a.root)?
            .to_string_lossy()
            .replace('\\', "/");
        let Ok(s) = fs::read_to_string(p) else {
            continue;
        };
        let key = format!("v1-{ext}-{:x}", Sha256::digest(s.as_bytes()));
        let sig = if let Some(v) = cache.get(&key) {
            hits += 1;
            v.clone()
        } else {
            let Some(v) = syntax::outline(ext, &s) else {
                continue;
            };
            cache.insert(key.clone(), v.clone());
            v
        };
        used.insert(key);
        names
            .entry(p.file_stem().unwrap().to_string_lossy().to_string())
            .or_default()
            .push(rel.clone());
        docs.insert(rel, sig);
    }
    if let Some(path) = a.cache {
        cache.retain(|k, _| used.contains(k));
        fs::write(path, serde_json::to_vec(&cache)?)?
    }
    let mut graph = BTreeMap::new();
    let mut score = BTreeMap::new();
    for (path, sig) in &docs {
        let mut edges = BTreeSet::new();
        for line in sig.lines().filter(|s| {
            ["import ", "from ", "use ", "mod ", "require("]
                .iter()
                .any(|k| s.contains(k))
        }) {
            for word in words(line) {
                if let Some(targets) = names.get(&word) {
                    for target in targets {
                        if target != path {
                            edges.insert(target.clone());
                        }
                    }
                }
            }
        }
        for t in &edges {
            *score.entry(t.clone()).or_insert(0usize) += 1
        }
        graph.insert(path, edges);
    }
    if let Some(path) = a.graph {
        fs::write(path, serde_json::to_vec_pretty(&graph)?)?
    }
    let mut files: Vec<_> = docs.iter().collect();
    files.sort_by_key(|(path, _)| {
        (
            !a.focus.as_ref().is_some_and(|f| path.contains(f)),
            std::cmp::Reverse(score.get(*path).copied().unwrap_or(0)),
            *path,
        )
    });
    let enc = tiktoken_rs::cl100k_base()?;
    let mut chunks = Vec::new();
    for (path, sig) in files {
        for line in sig.lines() {
            chunks.push(format!("{path}:{line}\n"))
        }
    }
    let out = pack(&enc, chunks, a.budget);
    eprintln!(
        "{} files | {} cached | {} / {} cl100k tokens",
        docs.len(),
        hits,
        enc.encode_ordinary(&out).len(),
        a.budget
    );
    print!("{out}");
    Ok(())
}
#[test]
fn fits() {
    let enc = tiktoken_rs::cl100k_base().unwrap();
    let out = pack(&enc, vec!["long ".repeat(99), "foo\n".into()], 8);
    assert_eq!(out, "foo\n");
}
