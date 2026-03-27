# Contributing Guide for WDL RS Parser

## Getting Started

This guide explains how to contribute to the WDL RS Parser project.

### Local Development Setup

```bash
# Clone the repository
git clone <repo-url>
cd wdl_rs_parser

# Build the project
cargo build --release

# Install for development
pip install -e .

# Run tests
cargo test
python test_module.py
```

---

## Project Structure

```
src/
├── lib.rs           # PyO3 module definition + Python API
├── parser.rs        # Core parsing logic (~300 lines)
├── validator.rs     # Validation logic (~200 lines)
├── analyzer.rs      # Analysis and patterns (~200 lines)
└── errors.rs        # Error types (~40 lines)

tests/
└── integration_tests.rs  # Integration tests (~150 lines)

examples/
├── example_1_basic_parsing.py
├── example_2_validation.py
├── example_3_analysis.py
└── example_4_complete_workflow.py
```

---

## Adding New Features

### Feature 1: New Validator Rule

**Where**: `src/validator.rs`

**Steps**:
1. Add a method to the `Validator` struct
2. Call it from `validate()` or `validate_detailed()`
3. Add unit test in the same file
4. Document in inline comments

**Example**:
```rust
impl Validator {
    fn check_naming_convention(&self, input: &str) -> Vec<String> {
        let task_regex = Regex::new(r"task\s+([a-z_]\w*)").unwrap();
        let mut errors = Vec::new();
        
        for capture in task_regex.captures_iter(input) {
            if let Some(name) = capture.get(1) {
                if !name.as_str().chars().all(|c| c.is_lowercase() || c == '_') {
                    errors.push(format!("Task '{}' should be lowercase", name.as_str()));
                }
            }
        }
        errors
    }
}
```

### Feature 2: New Analysis Metric

**Where**: `src/analyzer.rs`

**Steps**:
1. Add to `AnalysisResult` struct
2. Calculate in `analyze()` method
3. Add Python wrapper in `src/lib.rs`
4. Test in example script

**Example**:
```rust
pub struct AnalysisResult {
    // ... existing fields ...
    pub max_complexity_score: f64,  // NEW
}

// In analyze() method:
let max_complexity = analysis.tasks
    .iter()
    .map(|t| t.complexity_score)
    .fold(0.0, f64::max);

// In src/lib.rs:
dict.set_item("max_complexity_score", result.max_complexity_score)?;
```

### Feature 3: New DSL Construct

If you want to support new DSL features (e.g., `scatter`, `output { }`):

1. Update `src/parser.rs`:
   - Add new regex pattern
   - Extend `Task` or `Workflow` struct
   - Update parsing logic

2. Update `src/validator.rs`:
   - Add validation rules

3. Update `src/analyzer.rs`:
   - Add analysis logic if needed

4. Test thoroughly with `cargo test`

---

## Testing Guidelines

### Rust Tests

Write tests in the module file using `#[test]`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_inputs() {
        let parser = Parser::new();
        let input = "task test { input: file x }";
        let ast = parser.parse(input).unwrap();
        assert_eq!(ast.tasks.len(), 1);
    }
}
```

Run tests:
```bash
cargo test
```

### Python Tests

Create example scripts in `examples/`:

```python
import wdl_rs_parser

# Test code
result = wdl_rs_parser.PyParser.parse(code)
assert 'tasks' in result
```

Test manually:
```bash
python test_module.py
```

### Integration Tests

Add to `tests/integration_tests.rs`:

```rust
#[test]
fn test_full_workflow() {
    let parser = Parser::new();
    let validator = Validator::new();
    let analyzer = Analyzer::new();
    
    let ast = parser.parse(code).unwrap();
    let validation = validator.validate(code);
    let analysis = analyzer.analyze(&ast);
    
    assert!(validation.is_valid);
    assert!(analysis.task_count > 0);
}
```

---

## Code Style

### Rust Style

- Use `cargo fmt` to format code:
  ```bash
  cargo fmt
  ```

- Follow naming conventions:
  - `struct_name`: PascalCase
  - `function_name`: snake_case
  - `CONSTANT_NAME`: UPPER_SNAKE_CASE

- Add doc comments:
  ```rust
  /// Parse DSL text into AST
  ///
  /// # Arguments
  /// * `input` - The DSL string to parse
  ///
  /// # Returns
  /// Result containing AST or ParseError
  pub fn parse(&self, input: &str) -> Result<AST, ParseError>
  ```

### Python Style

- Use PEP 8 formatting
- Run `black` on example files:
  ```bash
  black examples/
  ```

---

## Documentation

### Adding to Code

- Doc comments for public items:
  ```rust
  /// Brief description
  ///
  /// Longer description if needed
  pub fn my_function() { }
  ```

- Inline comments for complex logic:
  ```rust
  // Check for balanced braces (O(n) scan)
  let mut count = 0;
  for ch in input.chars() { ... }
  ```

### Updating README

- Keep it current when adding features
- Update Architecture diagram if structure changes
- Add examples for new functionality

---

## Submitting Changes

### Checklist

- [ ] Code follows style guidelines
- [ ] Tests pass: `cargo test` ✓
- [ ] Python module works: `python examples/example_*.py` ✓
- [ ] Documentation updated
- [ ] No compiler warnings
- [ ] Changes don't break existing API

### Commit Message Format

```
Brief description of change

More detailed explanation if needed, explaining:
- What changed
- Why it changed
- How it relates to the project goals

Example:
  Added naming convention validator
  - Checks that task names are snake_case
  - Prevents naming inconsistencies
  - Helps maintain code quality
```

---

## Performance Considerations

When adding features:

1. **Time Complexity**: Keep operations O(n) or O(m)
   - Avoid nested loops when possible
   - Pre-compile expensive operations (like regex)

2. **Space Complexity**: Reuse structures
   - Don't clone large strings unnecessarily
   - Use references where possible

3. **Memory**: Profile larger workflows
   ```bash
   # Check memory usage
   /usr/bin/time -v cargo build
   ```

---

## Debugging Tips

### Rust Debugging

```bash
# Show detailed error messages
RUST_BACKTRACE=1 cargo test

# Use debug build for better file location info
cargo build
cargo test

# Add println! debug statements
println!("Debug: {:?}", variable);

# Use gdb (on Linux/Mac)
rust-gdb ./target/debug/wdl_rs_parser
```

### Python Debugging

```python
import wdl_rs_parser
import traceback

try:
    result = wdl_rs_parser.PyParser.parse(code)
except Exception as e:
    print(f"Error: {e}")
    traceback.print_exc()
```

---

## Areas for Contribution

### High Priority
- [ ] LSP (Language Server Protocol) support
- [ ] More sophisticated error messages with suggestions
- [ ] Performance optimization for very large files
- [ ] Type inference system

### Medium Priority
- [ ] Support for additional DSL features
- [ ] Better pattern detection heuristics
- [ ] IDE plugins (VSCode, IntelliJ)
- [ ] Web-based playground

### Low Priority
- [ ] Additional language bindings (Go, Ruby, etc.)
- [ ] Docker containerization
- [ ] CI/CD setup (GitHub Actions)

---

## Questions?

Refer to:
- `README.md` - Project overview
- `BUILD_GUIDE.md` - Build instructions
- `ARCHITECTURE.md` - Design decisions
- `EXPLANATION.md` - Code walkthroughs
- Source code comments

---

## License

By contributing, you agree that your contributions will be licensed under the same license as the project.
