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
    match etype {
        "#//EString" => "String".to_string(),
        "#//EBoolean" => "bool".to_string(),
        "#//EInt" => "i32".to_string(),
        "#//EDouble" => "f64".to_string(),
        "#//EFloat" => "f32".to_string(),
        "#//EJavaObject" => "String".to_string(),
        "#//EEnumerator" => "String".to_string(),
        "#//EDate" => "String".to_string(),
        _ => {
            etype.replace("#//", "")
        }
    }
}

fn main() {
    println!("ecore4Rust: Compiling EMF Models to Rust");
    let ecore_path = "../ecore_files/ecore.ecore";
    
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

    for node in root.descendants() {
        if node.tag_name().name() == "eClassifiers" {
            if let Some(type_attr) = node.attribute(("http://www.w3.org/2001/XMLSchema-instance", "type")) {
                if type_attr == "ecore:EClass" {
                    let mut e_class = ERustClass {
                        name: node.attribute("name").unwrap_or("Unnamed").to_string(),
                        attributes: Vec::new(),
                        references: Vec::new(),
                    };

                    for child in node.children() {
                        if child.tag_name().name() == "eStructuralFeatures" {
                            let feat_type = child.attribute(("http://www.w3.org/2001/XMLSchema-instance", "type")).unwrap_or("");
                            let mut name = child.attribute("name").unwrap_or("unnamed").to_string();
                            if name == "abstract" {
                                name = "r#abstract".to_string();
                            }
                            if name == "type" {
                                name = "r#type".to_string();
                            }
                            
                            let e_type = child.attribute("eType").unwrap_or("#//EObject");
                            
                            // Map attributes vs references
                            if feat_type == "ecore:EAttribute" {
                                let mut rust_type = map_ecore_type(e_type);
                                if rust_type == "EObject" { rust_type = "String".to_string(); }
                                e_class.attributes.push(ERustAttribute {
                                    name,
                                    rust_type,
                                });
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
    
    // --- Phase 4: Serialization to Disk ---
    let output_dir = "../ecore_generated";
    let src_dir = format!("{}/src", output_dir);
    if let Err(e) = fs::create_dir_all(&src_dir) {
        eprintln!("Failed to create output directory {}: {}", src_dir, e);
        return;
    }

    // 1. Write the Cargo.toml
    let cargo_toml_content = r#"[package]
name = "ecore_generated"
version = "0.1.0"
edition = "2024"

[dependencies]
"#;
    fs::write(format!("{}/Cargo.toml", output_dir), cargo_toml_content)
        .expect("Failed to write Cargo.toml");

    let mut mod_rs_content = String::from("// Auto-generated Ecore Framework\n\n");

    // 2. Iterate and write modules
    for ref_class in &generated_classes {
        let module_name = ref_class.name.to_lowercase();
        let file_path = format!("{}/{}.rs", src_dir, module_name);

        let template = ClassTemplate { class: ref_class };
        match template.render() {
            Ok(code) => {
                fs::write(&file_path, code).expect(&format!("Failed to write {}", file_path));
                // Add to lib.rs
                mod_rs_content.push_str(&format!("pub mod {};\n", module_name));
                mod_rs_content.push_str(&format!("pub use {}::*;\n", module_name));
            }
            Err(e) => eprintln!("Template rendering error for {}: {}", ref_class.name, e),
        }
    }

    // 3. Write lib.rs
    fs::write(format!("{}/lib.rs", src_dir), mod_rs_content)
        .expect("Failed to write lib.rs");

    println!("Successfully generated 'ecore_generated' crate to {}", output_dir);
}
