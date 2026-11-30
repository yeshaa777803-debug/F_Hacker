use std::{fs, io, path::Path};

#[derive(Debug, Clone)]
pub struct Finding {
    pub rule_id: &'static str,
    pub severity: &'static str,
    pub description: &'static str,
    pub location: String,
}

/// Read-only starter checks for a local text file.
/// This is a small demonstration rule set, not a complete security scanner.
pub fn inspect_file(path: &Path) -> io::Result<Vec<Finding>> {
    let content = fs::read_to_string(path)?;
    let mut findings = Vec::new();

    for (index, line) in content.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        let line_no = index + 1;

        if lower.contains("-----begin private key-----") {
            findings.push(Finding {
                rule_id: "YAI-SECRET-001",
                severity: "HIGH",
                description: "Possible private key material in source file",
                location: format!("line {line_no}"),
            });
        }

        if lower.contains("password=") || lower.contains("api_key=") || lower.contains("secret=") {
            findings.push(Finding {
                rule_id: "YAI-SECRET-002",
                severity: "MEDIUM",
                description: "Possible hard-coded credential or secret assignment",
                location: format!("line {line_no}"),
            });
        }

        if lower.contains("verify=false") || lower.contains("verify_peer(false)") {
            findings.push(Finding {
                rule_id: "YAI-TLS-001",
                severity: "MEDIUM",
                description: "Possible TLS certificate verification disabled",
                location: format!("line {line_no}"),
            });
        }
    }

    Ok(findings)
}

#[cfg(test)]
mod tests {
    #[test]
    fn crate_loads() {
        assert!(true);
    }
}
