//! Analyzer module for DSL analysis and pattern detection

use crate::parser::{AST, Task};
use std::collections::{HashMap, HashSet};

/// Analysis statistics
pub struct AnalysisResult {
    pub task_count: usize,
    pub total_inputs: usize,
    pub total_outputs: usize,
    pub avg_inputs_per_task: f64,
    pub tasks: Vec<TaskStat>,
}

/// Per-task statistics
#[derive(Debug, Clone)]
pub struct TaskStat {
    pub name: String,
    pub input_count: usize,
    pub output_count: usize,
    pub complexity_score: f64,
}

/// Pattern detection results
pub struct PatternResult {
    pub unused_inputs: Vec<String>,
    pub undeclared_outputs: Vec<String>,
    pub complexity_issues: Vec<String>,
}

/// The Analyzer performs data analysis and pattern detection
pub struct Analyzer;

impl Analyzer {
    /// Create a new analyzer
    pub fn new() -> Self {
        Analyzer
    }

    /// Analyze the AST and return statistics
    pub fn analyze(&self, ast: &AST) -> AnalysisResult {
        let mut tasks = Vec::new();
        let mut total_inputs = 0;
        let mut total_outputs = 0;

        for (_, task) in &ast.tasks {
            let input_count = task.inputs.len();
            let output_count = task.outputs.len();
            total_inputs += input_count;
            total_outputs += output_count;

            let complexity_score = self.calculate_complexity(task);

            tasks.push(TaskStat {
                name: task.name.clone(),
                input_count,
                output_count,
                complexity_score,
            });
        }

        let task_count = ast.tasks.len();
        let avg_inputs_per_task = if task_count > 0 {
            total_inputs as f64 / task_count as f64
        } else {
            0.0
        };

        AnalysisResult {
            task_count,
            total_inputs,
            total_outputs,
            avg_inputs_per_task,
            tasks,
        }
    }

    /// Detect patterns and potential issues
    pub fn detect_patterns(&self, ast: &AST) -> PatternResult {
        let mut unused_inputs = Vec::new();
        let mut undeclared_outputs = Vec::new();
        let mut complexity_issues = Vec::new();

        // Check for unused inputs (inputs not referenced in command)
        for (_, task) in &ast.tasks {
            for (input_name, _) in &task.inputs {
                if !task.command.contains(input_name) {
                    unused_inputs.push(format!("{}.{}", task.name, input_name));
                }
            }
        }

        // Check for high complexity
        for (_, task) in &ast.tasks {
            let complexity = self.calculate_complexity(task);
            if complexity > 5.0 {
                complexity_issues.push(format!(
                    "{}: complexity score {:.2}",
                    task.name, complexity
                ));
            }
        }

        // Check for tasks with outputs but empty commands
        for (_, task) in &ast.tasks {
            if !task.outputs.is_empty() && task.command.is_empty() {
                undeclared_outputs.push(format!(
                    "{}: has outputs but no command",
                    task.name
                ));
            }
        }

        PatternResult {
            unused_inputs,
            undeclared_outputs,
            complexity_issues,
        }
    }

    /// Generate a detailed report
    pub fn generate_report(&self, ast: &AST) -> String {
        let analysis = self.analyze(ast);
        let patterns = self.detect_patterns(ast);

        let mut report = String::new();
        report.push_str("=== ANALYSIS REPORT ===\n\n");

        report.push_str(&format!("Total Tasks: {}\n", analysis.task_count));
        report.push_str(&format!("Total Inputs: {}\n", analysis.total_inputs));
        report.push_str(&format!("Total Outputs: {}\n", analysis.total_outputs));
        report.push_str(&format!(
            "Average Inputs per Task: {:.2}\n\n",
            analysis.avg_inputs_per_task
        ));

        report.push_str("PER-TASK STATISTICS:\n");
        for task in &analysis.tasks {
            report.push_str(&format!(
                "  {}: {} inputs, {} outputs, complexity {:.2}\n",
                task.name, task.input_count, task.output_count, task.complexity_score
            ));
        }

        if !patterns.unused_inputs.is_empty() {
            report.push_str("\nPOTENTIAL ISSUES:\n");
            report.push_str("Unused Inputs:\n");
            for input in &patterns.unused_inputs {
                report.push_str(&format!("  - {}\n", input));
            }
        }

        if !patterns.complexity_issues.is_empty() {
            report.push_str("\nComplexity Issues:\n");
            for issue in &patterns.complexity_issues {
                report.push_str(&format!("  - {}\n", issue));
            }
        }

        report
    }

    /// Calculate complexity score for a task
    fn calculate_complexity(&self, task: &Task) -> f64 {
        let mut score = 0.0;

        // Base score from inputs and outputs
        score += task.inputs.len() as f64;
        score += task.outputs.len() as f64;

        // Command complexity
        let command_length = task.command.len() as f64;
        score += command_length / 50.0; // Normalize by assuming average command is 50 chars

        // Piping complexity
        let pipe_count = task.command.matches("|").count() as f64;
        score += pipe_count;

        // Conditional complexity
        if task.command.contains("if ") || task.command.contains("&&") {
            score += 1.0;
        }

        score
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{Task, AST};
    use std::collections::HashMap;

    #[test]
    fn test_analyze_task_count() {
        let mut tasks = HashMap::new();
        tasks.insert(
            "test".to_string(),
            Task {
                name: "test".to_string(),
                inputs: vec![("input".to_string(), "file".to_string())],
                command: "echo test".to_string(),
                outputs: vec![("output".to_string(), "file".to_string())],
            },
        );

        let ast = AST {
            tasks,
            workflows: HashMap::new(),
        };

        let analyzer = Analyzer::new();
        let result = analyzer.analyze(&ast);
        assert_eq!(result.task_count, 1);
        assert_eq!(result.total_inputs, 1);
        assert_eq!(result.total_outputs, 1);
    }
}
