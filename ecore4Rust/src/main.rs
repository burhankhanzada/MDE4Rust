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
        _ => {
            // Strip the "#//" prefix if it exists to get the generic type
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
                            let name = child.attribute("name").unwrap_or("unnamed").to_string();
                            let e_type = child.attribute("eType").unwrap_or("#//EObject");
                            
                            // Map attributes vs references
                            if feat_type == "ecore:EAttribute" {
                                e_class.attributes.push(ERustAttribute {
                                    name,
                                    rust_type: map_ecore_type(e_type),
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
    
    // Demonstrate Code Generation
    if !generated_classes.is_empty() {
        println!("\n--- Generated Output for '{}' ---", generated_classes[0].name);
        
        let template = ClassTemplate { class: &generated_classes[0] };
        match template.render() {
            Ok(code) => println!("{}", code),
            Err(e) => eprintln!("Template rendering error: {}", e),
        }
    }
}
