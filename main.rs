use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::process::ExitCode;

#[derive(Debug, Default, PartialEq, Eq)]
struct Summary {
    categories: BTreeMap<String, usize>,
    priorities: [usize; 3],
}

fn summarize(input: &str) -> Result<Summary, String> {
    let mut lines = input.lines();
    if lines.next().map(|line| line.trim_start_matches('\u{feff}').trim())
        != Some("category\tpriority")
    {
        return Err("line 1: expected category and priority separated by a tab".into());
    }

    let mut summary = Summary::default();
    for (index, line) in lines.enumerate() {
        let number = index + 2;
        if line.trim().is_empty() {
            continue;
        }

        let (category, priority) = line
            .split_once('\t')
            .ok_or_else(|| format!("line {number}: expected two tab-separated fields"))?;
        let category = category.trim();
        if category.is_empty() || priority.contains('\t') {
            return Err(format!("line {number}: expected a category and one priority"));
        }
        let priority = match priority.trim().to_ascii_lowercase().as_str() {
            "low" => 0,
            "medium" => 1,
            "high" => 2,
            _ => return Err(format!("line {number}: priority must be low, medium, or high")),
        };

        *summary.categories.entry(category.to_owned()).or_default() += 1;
        summary.priorities[priority] += 1;
    }
    Ok(summary)
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or("usage: support-ticket-summary <tickets.tsv>")?;
    if path == "--help" || path == "-h" {
        println!("Usage: support-ticket-summary <tickets.tsv>");
        return Ok(());
    }
    if args.next().is_some() {
        return Err("usage: support-ticket-summary <tickets.tsv>".into());
    }

    let input = fs::read_to_string(&path)
        .map_err(|error| format!("could not read {}: {error}", path.to_string_lossy()))?;
    let summary = summarize(&input)?;
    println!("Total tickets: {}", summary.priorities.iter().sum::<usize>());
    println!("By category");
    for (category, count) in summary.categories {
        println!("  {category}: {count}");
    }
    println!("By priority");
    for (priority, count) in ["low", "medium", "high"].into_iter().zip(summary.priorities) {
        println!("  {priority}: {count}");
    }
    Ok(())
}

fn main() -> ExitCode {
    if let Err(error) = run() {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_tickets_and_ignores_blank_lines() {
        let result = summarize("\u{feff}category\tpriority\r\nAccount\tHIGH\r\n\r\nAccount\tlow\r\n").unwrap();
        assert_eq!(result.categories.get("Account"), Some(&2));
        assert_eq!(result.priorities, [1, 0, 1]);
    }

    #[test]
    fn identifies_the_invalid_row() {
        let error = summarize("category\tpriority\nDevice\tlow\nAccount\turgent").unwrap_err();
        assert!(error.starts_with("line 3:"));
    }

    #[test]
    fn rejects_an_extra_field() {
        assert!(summarize("category\tpriority\nDevice\tlow\textra").is_err());
    }

    #[test]
    fn accepts_a_header_only_export() {
        assert_eq!(summarize("category\tpriority").unwrap(), Summary::default());
    }
}
