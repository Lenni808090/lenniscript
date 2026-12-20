use std::process::Command;

fn run_example(name: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_ls-run"))
        .arg(format!("examples/{}.ls", name))
        .output()
        .expect("ls-run must be executable; Node.js is required");
    assert!(
        output.status.success(),
        "{}: {}",
        name,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    stdout.split("Ausgabe des Programms:\n").last().unwrap().trim().to_owned()
}

#[test]
fn tutorial_examples() {
    assert_eq!(run_example("hello"), "42");
    assert_eq!(run_example("loops"), "10\n4");
    assert_eq!(run_example("types"), "12 Ada\nnull");
    assert_eq!(run_example("control"), "Grace\nthree");
}

#[test]
fn rejects_invalid_type() {
    let output = Command::new(env!("CARGO_BIN_EXE_ls-run"))
        .arg("tests/invalid-type.ls")
        .output()
        .expect("ls-run must be executable");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Expected Number, got String"));
}
