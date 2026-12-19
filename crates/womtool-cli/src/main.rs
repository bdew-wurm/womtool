use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use wom_format::{Joint, WomModel};

#[derive(Parser)]
#[command(name = "womtool", version, about = "WOM model file manipulation tool")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print information about a WOM model file
    Info {
        /// Path to the .wom file
        filename: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Command::Info { filename } => {
            let data = std::fs::read(&filename)?;
            let model = WomModel::read(&data)?;
            print_info(&filename, data.len(), &model);
            Ok(())
        }
    }
}

fn print_info(path: &std::path::Path, file_size: usize, model: &WomModel) {
    println!("File: {}", path.display());
    println!("Size: {file_size} bytes");
    println!("Meshes: {}", model.meshes.len());
    println!("Joints: {}", model.joints.len());

    for (i, mesh) in model.meshes.iter().enumerate() {
        println!();
        println!("Mesh {i}: {}", mesh.name);
        println!("  Vertices: {}", mesh.vertices.len());
        println!("  Indices: {} ({} triangles)", mesh.indices.len(), mesh.indices.len() / 3);
        let mut flags = Vec::new();
        if mesh.has_tangents {
            flags.push("tangents");
        }
        if mesh.has_binormal {
            flags.push("binormal");
        }
        if mesh.has_vertex_color {
            flags.push("vertex color");
        }
        if flags.is_empty() {
            println!("  Attributes: none");
        } else {
            println!("  Attributes: {}", flags.join(", "));
        }

        println!("  Materials: {}", mesh.materials.len());
        for (j, material) in mesh.materials.iter().enumerate() {
            println!("    [{j}] name: {:?}, texture: {:?}", material.name, material.texture_name);
            if let Some(props) = &material.properties {
                if let Some(emissive) = props.emissive {
                    println!("        emissive: {emissive:?}");
                }
                if let Some(shininess) = props.shininess {
                    println!("        shininess: {shininess}");
                }
                if let Some(specular) = props.specular {
                    println!("        specular: {specular:?}");
                }
                if let Some(transparency) = props.transparency_color {
                    println!("        transparency: {transparency:?}");
                }
            }
        }

        match &mesh.skinning {
            Some(skinning) => {
                let influences: usize = skinning.entries.iter().map(|e| e.influences.len()).sum();
                println!(
                    "  Skinning: {} joints, {} influences",
                    skinning.entries.len(),
                    influences
                );
            }
            None => println!("  Skinning: none"),
        }
    }

    if !model.joints.is_empty() {
        println!();
        println!("Joint hierarchy:");
        print_joint_tree(&model.joints);
    }
}

fn print_joint_tree(joints: &[Joint]) {
    let names: HashSet<&str> = joints.iter().map(|j| j.name.as_str()).collect();
    let mut children: HashMap<&str, Vec<&Joint>> = HashMap::new();
    let mut roots: Vec<&Joint> = Vec::new();

    for joint in joints {
        if joint.parent_name.is_empty() || !names.contains(joint.parent_name.as_str()) {
            roots.push(joint);
        } else {
            children
                .entry(joint.parent_name.as_str())
                .or_default()
                .push(joint);
        }
    }

    let mut visited: HashSet<&str> = HashSet::new();
    for root in &roots {
        print_joint_node(root, "", true, true, &children, &mut visited);
    }

    // Joints in cycles (or otherwise unreachable from a root) are printed as
    // additional roots so nothing is silently dropped.
    for joint in joints {
        if !visited.contains(joint.name.as_str()) {
            print_joint_node(joint, "", true, true, &children, &mut visited);
        }
    }
}

fn print_joint_node<'a>(
    joint: &'a Joint,
    prefix: &str,
    is_last: bool,
    is_root: bool,
    children: &HashMap<&str, Vec<&'a Joint>>,
    visited: &mut HashSet<&'a str>,
) {
    if !visited.insert(joint.name.as_str()) {
        return;
    }

    let blend = if joint.is_child_of_blend { " [blend]" } else { "" };
    if is_root {
        println!("{}{}", joint.name, blend);
    } else {
        let connector = if is_last { "└─ " } else { "├─ " };
        println!("{prefix}{connector}{}{}", joint.name, blend);
    }

    let child_prefix = if is_root {
        String::new()
    } else if is_last {
        format!("{prefix}   ")
    } else {
        format!("{prefix}│  ")
    };

    if let Some(kids) = children.get(joint.name.as_str()) {
        let count = kids.len();
        for (i, child) in kids.iter().enumerate() {
            print_joint_node(child, &child_prefix, i + 1 == count, false, children, visited);
        }
    }
}
