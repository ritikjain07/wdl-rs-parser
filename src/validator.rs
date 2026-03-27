//! Validator module for DSL syntax and semantic checking

use crate::parser::Parser;
use regex::Regex;

/// Represents a validation error with location information
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub message: String,
    pub line: usize,
}

/// Result of validation
pub struct ValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Result of detailed validation
pub struct DetailedValidationResult {
    pub is_valid: bool,
    pub errors: Vec<ValidationError>,
    pub warnings: Vec<String>,
}

/// The Validator performs syntax and semantic checking
pub struct Validator {
    bracket_regex: Regex,
    identifier_regex: Regex,
}

impl Validator {
    /// Create a new validator
    pub fn new() -> Self {
        Validator {
            bracket_regex: Regex::new(r"[{}]").unwrap(),
            identifier_regex: Regex::new(r"^[a-zA-Z_]\w*$").unwrap(),
        }
    }

    /// Validate DSL syntax
    pub fn validate(&self, input: &str) -> ValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check for balanced braces
        if !self.check_balanced_braces(input) {
            errors.push("Unbalanced braces detected".to_string());
        }

        // Check for valid task definitions
        let task_regex = Regex::new(r"task\s+(\w+)\s*\{").unwrap();
        for capture in task_regex.captures_iter(input) {
            if let Some(name) = capture.get(1) {
                if !self.identifier_regex.is_match(name.as_str()) {
                    errors.push(format!("Invalid task name: {}", name.as_str()));
                }
            }
        }

        // Check for missing commands in tasks
        let task_block_regex = Regex::new(r"task\s+\w+\s*\{[^}]*\}").unwrap();
        let command_regex = Regex::new(r"command\s*:").unwrap();
        for task_match in task_block_regex.find_iter(input) {
            let block = task_match.as_str();
            if !command_regex.is_match(block) {
                warnings.push("Task missing command section".to_string());
            }
        }

        // Check for undefined variables
        let undefined = self.check_undefined_variables(input);
        errors.extend(undefined);

        let is_valid = errors.is_empty();
        ValidationResult {
            is_valid,
            errors,
            warnings,
        }
    }

    /// Validate with detailed error information
    pub fn validate_detailed(&self, input: &str) -> DetailedValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check balanced braces with line numbers
        let lines: Vec<&str> = input.lines().collect();
        let mut brace_count = 0;

        for (line_num, line) in lines.iter().enumerate() {
            for ch in line.chars() {
                if ch == '{' {
                    brace_count += 1;
                } else if ch == '}' {
                    brace_count -= 1;
                    if brace_count < 0 {
                        errors.push(ValidationError {
                            message: "Unmatched closing brace".to_string(),
                            line: line_num + 1,
                        });
                    }
                }
            }
        }

        if brace_count != 0 {
            errors.push(ValidationError {
                message: "Unclosed brace detected".to_string(),
                line: lines.len(),
            });
        }

        // Validate task names
        let task_regex = Regex::new(r"task\s+(\w+)").unwrap();
        for (line_num, line) in lines.iter().enumerate() {
            for capture in task_regex.captures_iter(line) {
                if let Some(name) = capture.get(1) {
                    if !self.identifier_regex.is_match(name.as_str()) {
                        errors.push(ValidationError {
                            message: format!("Invalid identifier: {}", name.as_str()),
                            line: line_num + 1,
                        });
                    }
                }
            }
        }

        // Check for missing outputs
        let output_regex = Regex::new(r"output\s*:").unwrap();
        for (line_num, line) in lines.iter().enumerate() {
            if line.contains("task ") && line.contains("{") {
                // Track task blocks and check for outputs
                let mut in_task = true;
                let mut brace_balance = 0;
                
                for c in line.chars() {
                    if c == '{' { brace_balance += 1; }
                    if c == '}' { brace_balance -= 1; }
                }
                
                if brace_balance > 0 && !output_regex.is_match(line) {
                    // Check next lines for output section
                    let mut found_output = false;
                    for i in 1..5 {
                        if line_num + i < lines.len() && output_regex.is_match(lines[line_num + i]) {
                            found_output = true;
                            break;
                        }
                    }
                    
                    if !found_output {
                        warnings.push("Task may be missing output section".to_string());
                    }
                }
            }
        }

        let is_valid = errors.is_empty();
        DetailedValidationResult {
            is_valid,
            errors,
            warnings,
        }
    }

    /// Check for balanced braces
    fn check_balanced_braces(&self, input: &str) -> bool {
        let mut count = 0;
        for ch in input.chars() {
            if ch == '{' {
                count += 1;
            } else if ch == '}' {
                count -= 1;
            }
            if count < 0 {
                return false;
            }
        }
        count == 0
    }

    /// Check for undefined variables (basic check)
    fn check_undefined_variables(&self, input: &str) -> Vec<String> {
        let mut errors = Vec::new();
        let var_use_regex = Regex::new(r"\$\{(\w+)\}").unwrap();
        let var_decl_regex = Regex::new(r"(input|output)\s*:\s*(\w+)\s+(\w+)").unwrap();

        // Collect declared variables
        let mut declared = std::collections::HashSet::new();
        for capture in var_decl_regex.captures_iter(input) {
            if let Some(name) = capture.get(3) {
                declared.insert(name.as_str().to_string());
            }
        }

        // Check usage
        for capture in var_use_regex.captures_iter(input) {
            if let Some(var) = capture.get(1) {
                if !declared.contains(var.as_str()) {
                    errors.push(format!("Undefined variable: {}", var.as_str()));
                }
            }
        }

        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_balanced_braces() {
        let validator = Validator::new();
        assert!(validator.check_balanced_braces("task hello { }"));
        assert!(!validator.check_balanced_braces("task hello { "));
        assert!(!validator.check_balanced_braces("task hello } "));
    }

    #[test]
    fn test_validate_input() {
        let validator = Validator::new();
        let input = r#"
            task hello {
                input: file input_file
                command: echo "test"
                output: file result
            }
        "#;
        let result = validator.validate(input);
        assert!(result.is_valid);
    }
}
