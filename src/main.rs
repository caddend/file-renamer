use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::env;

#[derive(Clone)]
struct RenameRule {
    rule_type: RuleType,
    pattern: String,
    replacement: Option<String>,
}

#[derive(Clone)]
enum RuleType {
    Replace,
    Prefix,
    Suffix,
}

struct FileRename {
    old: String,
    new: String,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 3 {
        eprintln!("Usage: {} <directory> <rule_type> <pattern> [replacement]", args[0]);
        eprintln!("rule_type: replace, prefix, suffix");
        std::process::exit(1);
    }

    let dir = &args[1];
    let rule_type_str = &args[2];
    let pattern = &args[3];
    let replacement = args.get(4).cloned();

    let rule_type = match rule_type_str.as_str() {
        "replace" => RuleType::Replace,
        "prefix" => RuleType::Prefix,
        "suffix" => RuleType::Suffix,
        _ => {
            eprintln!("Invalid rule type. Use: replace, prefix, suffix");
            std::process::exit(1);
        }
    };

    let rule = RenameRule {
        rule_type,
        pattern: pattern.clone(),
        replacement,
    };

    match scan_and_preview(dir, &rule) {
        Ok(renames) => {
            if renames.is_empty() {
                println!("No files matched the pattern.");
                return;
            }

            println!("\nPreview of changes:");
            println!("{:-^60}", " Changes ");
            for rename in &renames {
                println!("{} → {}", rename.old, rename.new);
            }
            println!("{:-^60}", "");

            if confirm_action() {
                match execute_renames(dir, &renames) {
                    Ok(count) => println!("Successfully renamed {} file(s).", count),
                    Err(e) => eprintln!("Error during rename: {}", e),
                }
            } else {
                println!("Operation cancelled.");
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn scan_and_preview(dir: &str, rule: &RenameRule) -> io::Result<Vec<FileRename>> {
    let mut renames = Vec::new();
    
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() {
            if let Some(file_name) = path.file_name() {
                if let Some(name_str) = file_name.to_str() {
                    if let Some(new_name) = apply_rule(name_str, rule) {
                        if new_name != name_str {
                            renames.push(FileRename {
                                old: name_str.to_string(),
                                new: new_name,
                            });
                        }
                    }
                }
            }
        }
    }
    
    renames.sort_by(|a, b| a.old.cmp(&b.old));
    Ok(renames)
}

fn apply_rule(filename: &str, rule: &RenameRule) -> Option<String> {
    match rule.rule_type {
        RuleType::Replace => {
            if filename.contains(&rule.pattern) {
                let empty = String::new();
                let replacement = rule.replacement.as_ref().unwrap_or(&empty);
                Some(filename.replace(&rule.pattern, replacement))
            } else {
                None
            }
        }
        RuleType::Prefix => {
            Some(format!("{}{}", rule.pattern, filename))
        }
        RuleType::Suffix => {
            if let Some(dot_pos) = filename.rfind('.') {
                let (name, ext) = filename.split_at(dot_pos);
                Some(format!("{}{}{}", name, rule.pattern, ext))
            } else {
                Some(format!("{}{}", filename, rule.pattern))
            }
        }
    }
}

fn confirm_action() -> bool {
    print!("Apply these changes? (y/n): ");
    io::stdout().flush().ok();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();
    
    input.trim().to_lowercase() == "y"
}

fn execute_renames(dir: &str, renames: &[FileRename]) -> io::Result<usize> {
    let mut count = 0;
    
    for rename in renames {
        let old_path = PathBuf::from(dir).join(&rename.old);
        let new_path = PathBuf::from(dir).join(&rename.new);
        
        fs::rename(&old_path, &new_path)?;
        count += 1;
    }
    
    Ok(count)
}
