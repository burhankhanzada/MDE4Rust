use crate::evalue::EValue;
use crate::eclass::EClass;
use std::rc::Rc;
use std::cell::RefCell;

/// The base trait for all modeled objects in the MDE4Rust Ecore framework.
pub trait EObject {
    /// Returns the meta-class defining the structure of this object.
    fn e_class(&self) -> Rc<RefCell<EClass>>;

    /// Generic getter using the numeric feature ID.
    fn e_get(&self, feature_id: i32) -> Option<EValue>;

    /// Generic setter using the numeric feature ID.
    fn e_set(&mut self, feature_id: i32, value: EValue) -> Result<(), String>;
    
    /// Returns the parent container object, if any.
    fn e_container(&self) -> Option<Rc<RefCell<dyn EObject>>>;
}
