"""
Example 3: Analysis and Pattern Detection
Demonstrates code analysis, statistics, and pattern detection.
"""

import wdl_rs_parser

print("=" * 60)
print("EXAMPLE 3: Analysis and Pattern Detection")
print("=" * 60)

# Complex workflow
wdl_code = """
task read_file {
    input: file input_data string unused_param
    command: cat ${input_data} | head -100 > output.txt
    output: file processed
}

task transform {
    input: file data string format
    command: awk -F "${format}" '{print $1}' ${data} > transformed.txt
    output: file result
}

task aggregate {
    input: file data1 file data2
    command: cat ${data1} ${data2} | sort | uniq -c > aggregated.txt
    output: file summary
}

workflow data_pipeline {
    call read_file
    call transform
    call aggregate
}
"""

print("\n" + "=" * 40)
print("Analyzing workflow statistics:")
print("=" * 40)

analysis = wdl_rs_parser.PyAnalyzer.analyze(wdl_code)

print(f"Total Tasks: {analysis['task_count']}")
print(f"Total Inputs: {analysis['total_inputs']}")
print(f"Total Outputs: {analysis['total_outputs']}")
print(f"Average Inputs per Task: {analysis['average_inputs_per_task']:.2f}")

print("\nPer-Task Statistics:")
for task in analysis['tasks']:
    print(f"  {task['name']}:")
    print(f"    - Input count: {task['input_count']}")
    print(f"    - Output count: {task['output_count']}")
    print(f"    - Complexity score: {task['complexity_score']:.2f}")

print("\n" + "=" * 40)
print("Detecting patterns and issues:")
print("=" * 40)

patterns = wdl_rs_parser.PyAnalyzer.detect_patterns(wdl_code)

print(f"\nUnused Inputs: {patterns['unused_inputs']}")
print(f"Undeclared Outputs: {patterns['undeclared_outputs']}")
print(f"Complexity Issues: {patterns['complexity_issues']}")

if patterns['unused_inputs']:
    print("\n⚠ Warning: Found unused input parameters!")
    print("  These parameters are declared but not used in commands.")
    for unused in patterns['unused_inputs']:
        print(f"    - {unused}")

if patterns['complexity_issues']:
    print("\n⚠ Warning: Found complexity issues!")
    for issue in patterns['complexity_issues']:
        print(f"    - {issue}")
