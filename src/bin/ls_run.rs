use clap::Parser;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use lenniscript::compiler::Compiler;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[arg(required = true)]
    file_path: String,
}

fn main() {
    let cli = Cli::parse();
    let file_path = Path::new(&cli.file_path);

    // Überprüfen, ob die Datei existiert und eine .ls-Erweiterung hat
    if !file_path.exists() {
        eprintln!(
            "Fehler: Die angegebene Datei existiert nicht: {}",
            cli.file_path
        );
        std::process::exit(1);
    }

    if file_path.extension().unwrap_or_default() != "ls" {
        eprintln!("Fehler: Die angegebene Datei ist keine .ls-Datei");
        std::process::exit(1);
    }

    // Lesen des Inhalts der .ls-Datei
    let source = match fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Fehler beim Lesen der Datei: {}", e);
            std::process::exit(1);
        }
    };

    // Importieren und Ausführen der benötigten Module aus Ihrem Projekt
    let mut parser = lenniscript::parser::Parser::new();
    let ast = parser.produceAst(&source);
    println!("Geparster Code: {:?}", &ast);
    let mut type_checker = lenniscript::typechecker::TypeChecker::new();
    if let Err(error) = type_checker.check_program(&ast) {
        eprintln!("Type error: {:?}", error);
        std::process::exit(1);
    }

    // Compiler initialisieren
    let mut compiler = Compiler::new();

    // AST kompilieren
    let compiled_output = match compiler.compile_programm(&ast) {
        Ok(output) => output,
        Err(error) => {
            eprintln!("Compiler error: {}", error);
            std::process::exit(1);
        }
    };

    // Keep the program's stdin available and never overwrite an existing file.
    let js_output_path = format!("temp_output_{}.js", std::process::id());
    let mut output_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&js_output_path)
        .expect("Could not create temporary JavaScript file");
    if let Err(error) = output_file.write_all(compiled_output.as_bytes()) {
        drop(output_file);
        let _ = fs::remove_file(&js_output_path);
        eprintln!("Could not write generated JavaScript: {}", error);
        std::process::exit(1);
    }
    drop(output_file);
    println!("\nAusgabe des Programms:");
    let result = Command::new("node").arg(&js_output_path).status();
    let _ = fs::remove_file(&js_output_path);
    let status = match result {
        Ok(status) => status,
        Err(error) => {
            eprintln!("Could not run Node.js: {}", error);
            std::process::exit(1);
        }
    };
    if !status.success() {
        eprintln!(
            "\nProgramm wurde mit Fehlercode beendet: {}",
            status.code().unwrap_or(-1)
        );
        std::process::exit(status.code().unwrap_or(1));
    }
}
