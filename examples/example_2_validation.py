"""
Example 2: Validation
Demonstrates syntax validation and error detection.
"""

import wdl_rs_parser

print("=" * 60)
print("EXAMPLE 2: Validation")
print("=" * 60)

# Valid DSL
valid_code = """
task process_data {
    input: file data string pattern
    command: grep "${pattern}" ${data} > results.txt
    output: file matched
}
"""

# Invalid DSL with unbalanced braces
invalid_code = """
task broken_task {
    input: file data
    command: echo "test"
    output: file result
"""

print("\n" + "=" * 40)
print("Validating VALID code:")
print("=" * 40)

result = wdl_rs_parser.PyValidator.validate(valid_code)
print(f"Is Valid: {result['is_valid']}")
print(f"Errors: {result['errors']}")
print(f"Warnings: {result['warnings']}")

print("\n" + "=" * 40)
print("Validating INVALID code:")
print("=" * 40)

result = wdl_rs_parser.PyValidator.validate(invalid_code)
print(f"Is Valid: {result['is_valid']}")
print(f"Errors: {result['errors']}")
print(f"Warnings: {result['warnings']}")

print("\n" + "=" * 40)
print("Detailed validation:")
print("=" * 40)

detailed = wdl_rs_parser.PyValidator.validate_detailed(invalid_code)
print(f"Is Valid: {detailed['is_valid']}")
print(f"Errors: {detailed['errors']}")
print(f"Warnings: {detailed['warnings']}")
