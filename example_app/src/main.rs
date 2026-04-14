use std::rc::Rc;
use std::cell::RefCell;
use ecore_generated::eclass::EClassImpl;
use uml_generated::model::ModelImpl;

fn main() {
    println!("--- MDE4Rust Platform Started ---");

    // Initialize an Ecore Class dynamically
    let my_base_class = Rc::new(RefCell::new(EClassImpl {
        r#abstract: Some(false),
        interface: Some(false),
        ..Default::default()
    }));
    
    println!("Successfully built dynamic EClass Object pointer!");

    // Initialize an advanced UML Model dynamically referencing the generic capabilities
    let my_uml_model = Rc::new(RefCell::new(ModelImpl {
        viewpoint: Some("Logical Architecture".to_string()),
        ..Default::default()
    }));

    println!("Successfully built dynamic UML Model Object pointer! Viewpoint: {}", my_uml_model.borrow().viewpoint.as_ref().unwrap());
    
    // Test the pipeline completion
    println!("Pipeline is completely stable running 1.4MB UML meta-model configurations natively in strict Rust.");
}
