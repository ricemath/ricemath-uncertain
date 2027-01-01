Will inspect the repository rules and Maven workflow checks before changing the tag comparison.
Will add a dependency-free Node check and regression coverage for branch and tag refs.
Will preserve release triggers and publishing restrictions, and update the existing workflow contract checks.
Will run focused Java and release checks; the factory will run the full gate.
Inspected the workflow and its three contract checks; added the ref-type program, subprocess cases, and workflow assertions without changing the trigger or publish condition. Next run the focused Node and Rust checks and the Java gate steps.
Focused Central tests passed (17), workflow prerequisite checks passed (2), and release_workflows passed (4). Syntax and Rust formatting checks passed; Java compilation and metadata validation are running, followed by the native replay checks.
Java compilation and PackagingTest passed; the required offline native library build passed. Running the exact Java gate section and focused clippy now; ref tests also cover manual tag starts, strict suffix rejection, and an absent ref type.
