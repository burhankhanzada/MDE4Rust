use askama::Template;
use roxmltree::Document;
use std::fs;

// The abstract context passed to the Askama template
struct ERustClass {
    name: String,
    attributes: Vec<ERustAttribute>,
    references: Vec<ERustReference>,
}

struct ERustAttribute {
    name: String,
    rust_type: String,
}

struct ERustReference {
    name: String,
    target_type: String,
}

#[derive(Template)]
#[template(path = "class.rs.j2", escape = "none")]
struct ClassTemplate<'a> {
    class: &'a ERustClass,
}

fn map_ecore_type(etype: &str) -> String {
    let base_type = if let Some(idx) = etype.find("#//") {
        &etype[idx + 3..]
    } else {
        etype
    };

    match base_type {
        "EString" | "String" => "String".to_string(),
        "EBoolean" | "Boolean" => "bool".to_string(),
        "EInt" | "Integer" | "UnlimitedNatural" => "i32".to_string(),
        "EDouble" | "Real" => "f64".to_string(),
        "EFloat" => "f32".to_string(),
        "EJavaObject" | "EJavaClass" => "String".to_string(),
        "EEnumerator" => "String".to_string(),
        "EDate" => "String".to_string(),
        _ => {
            let mut name = base_type.to_string();
            if let Some(slash_idx) = name.find('/') {
                name = name[..slash_idx].to_string(); // Handles relative deep paths
            }
            name
        }
    }
}

fn main() {
    println!("ecore4Rust: Compiling EMF Models to Rust");
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("Usage: ecore4Rust <input_ecore_path> <output_dir> <output_crate_name>");
        std::process::exit(1);
    }
    
    let ecore_path = &args[1];
    let output_dir = &args[2];
    let output_crate_name = &args[3];
    
    let xml_data = match fs::read_to_string(ecore_path) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Failed to read {}: {}", ecore_path, e);
            return;
        }
    };

    let doc = Document::parse(&xml_data).expect("Valid XML document required");
    let root = doc.root_element();

    let mut generated_classes = Vec::new();
    let mut generated_enums = Vec::new();

    for node in root.descendants() {
        if node.tag_name().name() == "eClassifiers" {
            if let Some(type_attr) = node.attribute(("http://www.w3.org/2001/XMLSchema-instance", "type")) {
                if type_attr == "ecore:EEnum" || type_attr == "ecore:EDataType" {
                     generated_enums.push(node.attribute("name").unwrap_or("Unnamed").to_string());
                } else if type_attr == "ecore:EClass" {
                    let mut e_class = ERustClass {
                        name: node.attribute("name").unwrap_or("Unnamed").to_string(),
                        attributes: Vec::new(),
                        references: Vec::new(),
                    };

                    for child in node.children() {
                        if child.tag_name().name() == "eStructuralFeatures" {
                            let feat_type = child.attribute(("http://www.w3.org/2001/XMLSchema-instance", "type")).unwrap_or("");
                            let mut name = child.attribute("name").unwrap_or("unnamed").to_string();
                            if name == "abstract" { name = "r#abstract".to_string(); }
                            if name == "type" { name = "r#type".to_string(); }
                            if name == "macro" { name = "r#macro".to_string(); }
                            if name == "box" { name = "r#box".to_string(); }
                            
                            let e_type = child.attribute("eType").unwrap_or("#//EObject");
                            
                            if feat_type == "ecore:EAttribute" {
                                let mut rust_type = map_ecore_type(e_type);
                                if rust_type == "EObject" { rust_type = "String".to_string(); }
                                e_class.attributes.push(ERustAttribute { name, rust_type });
                            } else if feat_type == "ecore:EReference" {
                                e_class.references.push(ERustReference {
                                    name,
                                    target_type: map_ecore_type(e_type),
                                });
                            }
                        }
                    }
                    generated_classes.push(e_class);
                }
            }
        }
    }

    println!("Total EClasses extracted: {}", generated_classes.len());
    println!("Total Enums/DataTypes extracted: {}", generated_enums.len());
    
    let src_dir = format!("{}/src", output_dir);
    if let Err(e) = fs::create_dir_all(&src_dir) {
        eprintln!("Failed to create output directory {}: {}", src_dir, e);
        return;
    }

    let mut cargo_toml_content = format!(r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"

[dependencies]
"#, output_crate_name);

    if output_crate_name != "ecore_generated" {
        cargo_toml_content.push_str("ecore_generated = { path = \"../ecore_generated\" }\n");
    }

    fs::write(format!("{}/Cargo.toml", output_dir), cargo_toml_content).expect("Failed to write Cargo.toml");

    let mut mod_rs_content = String::from("// Auto-generated Ecore Framework\n\n");
    
    if output_crate_name != "ecore_generated" {
        // Forward ECore types recursively for UML to work natively
        mod_rs_content.push_str("pub use ecore_generated::*;\n\n");
    }

    for e in &generated_enums {
        mod_rs_content.push_str(&format!("pub type {} = String;\n", e));
    }

    for ref_class in &generated_classes {
        let module_name = ref_class.name.to_lowercase();
        let file_path = format!("{}/{}.rs", src_dir, module_name);

        let mut rust_mod_name = module_name.clone();
        if vec!["type", "macro", "box", "fn", "enum", "struct", "trait", "impl", "use", "mod", "pub", "crate", "abstract", "const"].contains(&rust_mod_name.as_str()) {
            rust_mod_name = format!("r#{}", rust_mod_name);
        }

        let template = ClassTemplate { class: ref_class };
        match template.render() {
            Ok(code) => {
                fs::write(&file_path, code).expect(&format!("Failed to write {}", file_path));
                mod_rs_content.push_str(&format!("pub mod {};\n", rust_mod_name));
                mod_rs_content.push_str(&format!("pub use {}::*;\n", rust_mod_name));
            }
            Err(e) => eprintln!("Template error: {}", e),
        }
    }

    fs::write(format!("{}/lib.rs", src_dir), mod_rs_content).expect("Failed to write lib.rs");

    println!("Successfully generated '{}' crate to {}", output_crate_name, output_dir);
}
