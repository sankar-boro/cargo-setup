use clap::{Arg, ArgAction, Command};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command as StdCommand;
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let matches = Command::new("cargo-quickstart")
        .about("Quickly create a new Rust project with common dependencies")
        .version("0.1.0")
        .arg(
            Arg::new("name")
                .help("Name of the project to create")
                .required(true)
                .index(1),
        )
        .arg(
            Arg::new("bin")
                .long("bin")
                .help("Create a binary project (default)")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("lib")
                .long("lib")
                .help("Create a library project")
                .action(ArgAction::SetTrue),
        )
        .get_matches();

    let project_name = matches.get_one::<String>("name").unwrap();
    let is_lib = matches.get_flag("lib");

    create_project(project_name, is_lib)?;
    
    println!("✅ Project '{}' created successfully!", project_name);
    println!("📦 Added dependencies: tokio, serde, serde_json, tracing, tracing_subscriber, log");
    println!("🚀 You can now run: cd {}", project_name);

    Ok(())
}

fn create_project(name: &str, is_lib: bool) -> Result<()> {
    // Create project using cargo new
    let mut cargo_cmd = StdCommand::new("cargo");
    cargo_cmd.arg("new");
    
    if is_lib {
        cargo_cmd.arg("--lib");
    }
    
    cargo_cmd.arg(name);
    
    let status = cargo_cmd.status()
        .context("Failed to execute 'cargo new'. Make sure cargo is installed and in PATH")?;
    
    if !status.success() {
        anyhow::bail!("Failed to create project with cargo new");
    }

    // Add dependencies to Cargo.toml
    add_dependencies(name)?;

    // Create a basic main.rs or lib.rs with common imports
    if is_lib {
        create_lib_template(name)?;
    } else {
        create_bin_template(name)?;
    }

    Ok(())
}

fn add_dependencies(project_name: &str) -> Result<()> {
    let cargo_toml_path = Path::new(project_name).join("Cargo.toml");
    
    let cargo_toml_content = fs::read_to_string(&cargo_toml_path)
        .context("Failed to read Cargo.toml")?;
    
    let mut cargo_toml: toml::Value = toml::from_str(&cargo_toml_content)
        .context("Failed to parse Cargo.toml")?;

    // Get the dependencies table or create it if it doesn't exist
    let deps = cargo_toml
        .as_table_mut()
        .context("Invalid Cargo.toml structure")?
        .entry("dependencies")
        .or_insert(toml::Value::Table(toml::value::Table::new()))
        .as_table_mut()
        .context("Dependencies is not a table")?;

    // Add the dependencies
    deps.insert("tokio".to_string(), toml::Value::Table({
        let mut table = toml::value::Table::new();
        table.insert("version".to_string(), toml::Value::String("1.0".to_string()));
        table.insert("features".to_string(), toml::Value::Array(vec![
            toml::Value::String("macros".to_string()),
            toml::Value::String("rt".to_string()),
            toml::Value::String("rt-multi-thread".to_string())
        ]));
        table
    }));

    deps.insert("serde".to_string(), toml::Value::Table({
        let mut table = toml::value::Table::new();
        table.insert("version".to_string(), toml::Value::String("1.0".to_string()));
        table.insert("features".to_string(), toml::Value::Array(vec![
            toml::Value::String("derive".to_string())
        ]));
        table
    }));

    deps.insert("serde_json".to_string(), toml::Value::String("1.0".to_string()));
    deps.insert("tracing".to_string(), toml::Value::String("0.1".to_string()));
    deps.insert("tracing-subscriber".to_string(), toml::Value::String("0.3".to_string()));
    deps.insert("log".to_string(), toml::Value::String("0.4".to_string()));

    // Write the updated Cargo.toml
    let updated_content = toml::to_string_pretty(&cargo_toml)
        .context("Failed to serialize updated Cargo.toml")?;
    
    fs::write(&cargo_toml_path, updated_content)
        .context("Failed to write updated Cargo.toml")?;

    Ok(())
}

fn create_bin_template(project_name: &str) -> Result<()> {
    let main_rs_path = Path::new(project_name).join("src").join("main.rs");
    
    let main_content = r#"use serde::{Deserialize, Serialize};
use tracing::{info, Level};
use tracing_subscriber;

#[derive(Debug, Serialize, Deserialize)]
struct ExampleData {
    name: String,
    value: i32,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting application");

    // Example of using serde
    let data = ExampleData {
        name: "test".to_string(),
        value: 42,
    };

    let json = serde_json::to_string_pretty(&data).unwrap();
    println!("Serialized data: {}", json);

    // Example async function
    let result = some_async_function().await;
    info!("Async function result: {}", result);

    info!("Application finished");
}

async fn some_async_function() -> String {
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    "Hello from async!".to_string()
}
"#;

    fs::write(&main_rs_path, main_content)
        .context("Failed to write main.rs template")?;

    Ok(())
}

fn create_lib_template(project_name: &str) -> Result<()> {
    let lib_rs_path = Path::new(project_name).join("src").join("lib.rs");
    
    let lib_content = r#"use serde::{Deserialize, Serialize};
use tracing::{info, instrument};

#[derive(Debug, Serialize, Deserialize)]
pub struct ExampleData {
    pub name: String,
    pub value: i32,
}

/// Example function that demonstrates async and tracing
#[instrument]
pub async fn process_data(data: ExampleData) -> Result<String, String> {
    info!("Processing data: {:?}", data);
    
    // Simulate some async work
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    
    let json = serde_json::to_string_pretty(&data)
        .map_err(|e| e.to_string())?;
    
    info!("Successfully processed data");
    Ok(json)
}

/// Initialize tracing for the library
pub fn init_tracing() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_process_data() {
        let test_data = ExampleData {
            name: "test".to_string(),
            value: 123,
        };

        let result = process_data(test_data).await;
        assert!(result.is_ok());
    }
}
"#;

    fs::write(&lib_rs_path, lib_content)
        .context("Failed to write lib.rs template")?;

    Ok(())
}