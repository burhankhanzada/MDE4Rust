use crate::efeature::EFeature;
use std::rc::Rc;
use std::cell::RefCell;

/// EClass is the meta-object defining the structure and features for all EObject instances.
#[derive(Clone)]
pub struct EClass {
    pub name: String,
    pub e_structural_features: Vec<Rc<RefCell<EFeature>>>,
}

impl EClass {
    pub fn new(name: String) -> Self {
        Self {
            name,
            e_structural_features: Vec::new(),
        }
    }

    /// Appends an EFeature (e.g. Attribute or Reference) to this meta-class definition.
    pub fn add_feature(&mut self, feature: EFeature) {
        self.e_structural_features.push(Rc::new(RefCell::new(feature)));
    }
}
