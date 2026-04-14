use roxmltree::Document;
use std::fs;

fn main() {
    println!("ecore4Rust: MDE4Rust Code Generator");
    println!("-----------------------------------");

    // Eventually this will take arguments, but for now we look for the ecore model
    let ecore_path = "../ecore_files/ecore.ecore";

    let xml_data = match fs::read_to_string(ecore_path) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Failed to read {}: {}", ecore_path, e);
            return;
        }
    };

    println!("Successfully loaded {}", ecore_path);

    let doc = match Document::parse(&xml_data) {
        Ok(doc) => doc,
        Err(e) => {
            eprintln!("Failed to parse XML: {}", e);
            return;
        }
    };

    // Iterate over EPackage, EClass, etc.
    let root = doc.root_element();
    println!("Root element: {}", root.tag_name().name());

    let mut classes = 0;
    for node in root.descendants() {
        if node.tag_name().name() == "eClassifiers" {
            if let Some(type_attr) =
                node.attribute(("http://www.w3.org/2001/XMLSchema-instance", "type"))
            {
                if type_attr == "ecore:EClass" {
                    classes += 1;
                    let name = node.attribute("name").unwrap_or("Unnamed");
                    println!("Found EClass: {}", name);
                }
            }
        }
    }

    println!("Total EClasses found: {}", classes);
}
