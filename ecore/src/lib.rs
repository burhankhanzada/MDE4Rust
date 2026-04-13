pub mod evalue;
pub mod eobject;
pub mod efeature;
pub mod eclass;
pub mod epackage;

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use std::cell::RefCell;
    use eclass::EClass;
    use evalue::EValue;
    use eobject::EObject;

    struct MyMockClass {
        e_class: Rc<RefCell<EClass>>,
        name: Option<String>,
    }

    impl MyMockClass {
        fn new(e_class: Rc<RefCell<EClass>>) -> Self {
            Self {
                e_class,
                name: None,
            }
        }
    }

    impl EObject for MyMockClass {
        fn e_class(&self) -> Rc<RefCell<EClass>> {
            self.e_class.clone()
        }

        fn e_get(&self, feature_id: i32) -> Option<EValue> {
            if feature_id == 1 {
                if let Some(ref n) = self.name {
                    return Some(EValue::EString(n.clone()));
                }
            }
            Some(EValue::Null)
        }

        fn e_set(&mut self, feature_id: i32, value: EValue) -> Result<(), String> {
            if feature_id == 1 {
                if let EValue::EString(s) = value {
                    self.name = Some(s);
                    return Ok(());
                } else {
                    return Err("Expected string".to_string());
                }
            }
            Err("Feature not found".to_string())
        }

        fn e_container(&self) -> Option<Rc<RefCell<dyn EObject>>> {
            None
        }
    }

    #[test]
    fn it_works() {
        // Initialize an ecore meta-class
        let e_class = Rc::new(RefCell::new(EClass::new("TestClass".to_string())));
        
        // Instantiate the object (normally this is handled via a Factory)
        let mut obj = MyMockClass::new(e_class.clone());
        
        // Use generic reflection API to mutate
        let _ = obj.e_set(1, EValue::EString("Hello Ecore".to_string()));
        
        // Use generic reflection API to retrieve
        if let Some(EValue::EString(val)) = obj.e_get(1) {
            assert_eq!(val, "Hello Ecore");
        } else {
            panic!("Value mismatch");
        }
    }
}
