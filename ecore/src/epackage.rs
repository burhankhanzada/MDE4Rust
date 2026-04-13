use std::rc::Rc;
use std::cell::RefCell;
use crate::eclass::EClass;

/// EPackage contains a collection of EClasses (model schemas).
pub struct EPackage {
    pub name: String,
    pub ns_uri: String,
    pub ns_prefix: String,
    pub e_classifiers: Vec<Rc<RefCell<EClass>>>,
}

impl EPackage {
    pub fn new(name: String, ns_uri: String, ns_prefix: String) -> Self {
        Self {
            name,
            ns_uri,
            ns_prefix,
            e_classifiers: Vec::new(),
        }
    }
    
    /// Adds an EClass to this package container.
    pub fn add_class(&mut self, eclass: Rc<RefCell<EClass>>) {
        self.e_classifiers.push(eclass);
    }
}
