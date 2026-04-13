use std::rc::{Rc, Weak};
use std::cell::RefCell;
use crate::eobject::EObject;

/// EValue wraps different primitive and object types, handling typing generically
/// for the `e_get` and `e_set` APIs.
#[derive(Clone)]
pub enum EValue {
    // Primitives
    EBoolean(bool),
    EInt(i32),
    EFloat(f32),
    EDouble(f64),
    EString(String),

    // References
    EObject(Rc<RefCell<dyn EObject>>),
    EObjectWeak(Weak<RefCell<dyn EObject>>),

    // Multiplicity > 1 (Lists)
    EObjectList(Vec<Rc<RefCell<dyn EObject>>>),

    // Null/Unset
    Null,
}
