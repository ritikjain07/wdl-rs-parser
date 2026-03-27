//! Parser module for WDL-inspired DSL
//!
//! Implements a recursive descent parser for a simplified workflow definition language.
//! The grammar supports tasks, workflows, and variable declarations.

use regex::Regex;
use std::collections::HashMap;
use crate::errors::ParseError;
use pyo3::prelude::*;

/// Represents a parsed task in the DSL
#[derive(Debug, Clone)]
pub struct Task {
    pub name: String,
    pub inputs: Vec<(String, String)>,
    pub command: String,
    pub outputs: Vec<(String, String)>,
}

/// Represents a parsed workflow
#[derive(Debug, Clone)]
pub struct Workflow {
    pub name: String,
    pub tasks: Vec<String>,
}

/// Abstract Syntax Tree for the parsed DSL
#[derive(Debug, Clone)]
pub struct AST {
    pub tasks: HashMap<String, Task>,
    pub workflows: HashMap<String, Workflow>,
}

impl AST {
    /// Convert AST to Python-friendly dictionary
    pub fn to_python_dict(&self, py: Python) -> PyObject {
        let dict = pyo3::types::PyDict::new(py);
        
        let tasks_dict = pyo3::types::PyDict::new(py);
        for (name, task) in &self.tasks {
            let task_dict = pyo3::types::PyDict::new(py);
            let inputs = task.inputs.iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>();
            let outputs = task.outputs.iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>();
            
            task_dict.set_item("name", &task.name).unwrap();
            task_dict.set_item("inputs", inputs).unwrap();
            task_dict.set_item("command", &task.command).unwrap();
            task_dict.set_item("outputs", outputs).unwrap();
            
            tasks_dict.set_item(name, task_dict).unwrap();
        }
        
        let workflows_dict = pyo3::types::PyDict::new(py);
        for (name, wf) in &self.workflows {
            let wf_dict = pyo3::types::PyDict::new(py);
            wf_dict.set_item("name", &wf.name).unwrap();
            wf_dict.set_item("tasks", &wf.tasks).unwrap();
            workflows_dict.set_item(name, wf_dict).unwrap();
        }
        
        dict.set_item("tasks", tasks_dict).unwrap();
        dict.set_item("workflows", workflows_dict).unwrap();
        
        dict.into()
    }

    /// Pretty-print the AST
    pub fn pretty_print(&self) -> String {
        let mut output = String::new();
        
        output.push_str("=== PARSED AST ===\n\n");
        
        output.push_str("TASKS:\n");
        for (name, task) in &self.tasks {
            output.push_str(&format!("  Task: {}\n", name));
            output.push_str("    Inputs:\n");
            for (iname, itype) in &task.inputs {
                output.push_str(&format!("      {} : {}\n", iname, itype));
            }
            output.push_str(&format!("    Command: {}\n", task.command));
            output.push_str("    Outputs:\n");
            for (oname, otype) in &task.outputs {
                output.push_str(&format!("      {} : {}\n", oname, otype));
            }
        }
        
        output.push_str("\nWORKFLOWS:\n");
        for (name, wf) in &self.workflows {
            output.push_str(&format!("  Workflow: {}\n", name));
            output.push_str(&format!("    Tasks: {:?}\n", wf.tasks));
        }
        
        output
    }
}

/// The Parser struct handles parsing DSL text into an AST
pub struct Parser {
    task_regex: Regex,
    workflow_regex: Regex,
    input_regex: Regex,
    output_regex: Regex,
    command_regex: Regex,
}

impl Parser {
    /// Create a new parser with compiled regex patterns
    pub fn new() -> Self {
        Parser {
            task_regex: Regex::new(r"task\s+(\w+)\s*\{").unwrap(),
            workflow_regex: Regex::new(r"workflow\s+(\w+)\s*\{").unwrap(),
            input_regex: Regex::new(r"input\s*:\s*(\w+)\s+(\w+)").unwrap(),
            output_regex: Regex::new(r"output\s*:\s*(\w+)\s+(\w+)").unwrap(),
            command_regex: Regex::new(r#"command\s*:\s*["\'](.+?)["\']"#).unwrap(),
        }
    }

    /// Parse the input string into an AST
    pub fn parse(&self, input: &str) -> Result<AST, ParseError> {
        let mut tasks = HashMap::new();
        let mut workflows = HashMap::new();

        // Clean the input
        let cleaned = self.clean_input(input);

        // Extract tasks
        for task_match in self.task_regex.captures_iter(&cleaned) {
            let task_name = task_match.get(1)
                .ok_or_else(|| ParseError::new("Failed to extract task name"))?
                .as_str()
                .to_string();

            // Find task block
            let task_start = task_match.get(0).unwrap().end();
            if let Some(task_block) = self.extract_block(&cleaned, task_start) {
                let task = self.parse_task(&task_name, &task_block)?;
                tasks.insert(task_name, task);
            }
        }

        // Extract workflows
        for wf_match in self.workflow_regex.captures_iter(&cleaned) {
            let wf_name = wf_match.get(1)
                .ok_or_else(|| ParseError::new("Failed to extract workflow name"))?
                .as_str()
                .to_string();

            let wf_start = wf_match.get(0).unwrap().end();
            if let Some(wf_block) = self.extract_block(&cleaned, wf_start) {
                let workflow = self.parse_workflow(&wf_name, &wf_block)?;
                workflows.insert(wf_name, workflow);
            }
        }

        if tasks.is_empty() && workflows.is_empty() {
            return Err(ParseError::new("No tasks or workflows found in input"));
        }

        Ok(AST { tasks, workflows })
    }

    /// Parse a single task
    fn parse_task(&self, name: &str, block: &str) -> Result<Task, ParseError> {
        let mut inputs = Vec::new();
        let mut command = String::new();
        let mut outputs = Vec::new();

        // Parse inputs
        for input_match in self.input_regex.captures_iter(block) {
            let var_type = input_match.get(1)
                .ok_or_else(|| ParseError::new("Failed to extract input type"))?
                .as_str()
                .to_string();
            let var_name = input_match.get(2)
                .ok_or_else(|| ParseError::new("Failed to extract input name"))?
                .as_str()
                .to_string();
            inputs.push((var_name, var_type));
        }

        // Parse command
        if let Some(cmd_match) = self.command_regex.captures(block) {
            if let Some(cmd) = cmd_match.get(1) {
                command = cmd.as_str().to_string();
            }
        }

        // Parse outputs
        for output_match in self.output_regex.captures_iter(block) {
            let var_type = output_match.get(1)
                .ok_or_else(|| ParseError::new("Failed to extract output type"))?
                .as_str()
                .to_string();
            let var_name = output_match.get(2)
                .ok_or_else(|| ParseError::new("Failed to extract output name"))?
                .as_str()
                .to_string();
            outputs.push((var_name, var_type));
        }

        Ok(Task {
            name: name.to_string(),
            inputs,
            command,
            outputs,
        })
    }

    /// Parse a single workflow
    fn parse_workflow(&self, name: &str, block: &str) -> Result<Workflow, ParseError> {
        // Extract task calls from workflow
        let task_call_regex = Regex::new(r"call\s+(\w+)").unwrap();
        let mut tasks = Vec::new();

        for call_match in task_call_regex.captures_iter(block) {
            if let Some(task_name) = call_match.get(1) {
                tasks.push(task_name.as_str().to_string());
            }
        }

        Ok(Workflow {
            name: name.to_string(),
            tasks,
        })
    }

    /// Remove comments and normalize whitespace
    fn clean_input(&self, input: &str) -> String {
        input
            .lines()
            .filter(|line| !line.trim().starts_with("#"))
            .collect::<Vec<_>>()
            .join("\n")
            .replace("\r", "")
    }

    /// Extract a complete block delimited by braces
    fn extract_block(&self, text: &str, start: usize) -> Option<String> {
        let remaining = text.get(start..)?;
        let mut brace_count = 0;
        let mut end = 0;
        let mut found_open = false;

        for (i, ch) in remaining.chars().enumerate() {
            if ch == '{' {
                found_open = true;
                brace_count += 1;
            } else if ch == '}' {
                brace_count -= 1;
                if found_open && brace_count == 0 {
                    end = i;
                    break;
                }
            }
        }

        if brace_count == 0 && found_open {
            Some(remaining.get(..=end)?.to_string())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_task() {
        let input = r#"
            task hello {
                input: file input_file
                command: echo "Hello World"
                output: file result
            }
        "#;

        let parser = Parser::new();
        let result = parser.parse(input);
        assert!(result.is_ok());

        let ast = result.unwrap();
        assert_eq!(ast.tasks.len(), 1);
    }
}
