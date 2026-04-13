#[derive(Clone, Debug, PartialEq)]
pub enum EFeatureType {
    EAttribute,
    EReference,
}

/// Represents structural features (attributes and references) of an EClass.
#[derive(Clone)]
pub struct EFeature {
    pub name: String,
    pub feature_id: i32,
    pub feature_type: EFeatureType,
    pub lower_bound: i32,
    pub upper_bound: i32,
    /// specific to EReference, indicating if it's a compositional relation
    pub is_containment: bool,
}

impl EFeature {
    /// Helper to instantiate an attribute feature.
    pub fn new_attribute(name: String, feature_id: i32) -> Self {
        Self {
            name,
            feature_id,
            feature_type: EFeatureType::EAttribute,
            lower_bound: 0,
            upper_bound: 1,
            is_containment: false,
        }
    }

    /// Helper to instantiate a reference feature.
    pub fn new_reference(name: String, feature_id: i32, is_containment: bool) -> Self {
        Self {
            name,
            feature_id,
            feature_type: EFeatureType::EReference,
            lower_bound: 0,
            upper_bound: 1,
            is_containment,
        }
    }
}
