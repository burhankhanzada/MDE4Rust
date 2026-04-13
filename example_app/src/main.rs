use std::rc::Rc;
use std::cell::RefCell;

// Bring in our new framework traits
use ecore::eclass::EClass;
use ecore::efeature::EFeature;
use ecore::eobject::EObject;
use ecore::evalue::EValue;

// 1. The typed Struct representation
struct Person {
    e_class: Rc<RefCell<EClass>>,
    name: Option<String>,
    best_friend: Option<Rc<RefCell<dyn EObject>>>,
}

// 2. The standard EObject mapping 
impl EObject for Person {
    fn e_class(&self) -> Rc<RefCell<EClass>> {
        self.e_class.clone()
    }

    fn e_get(&self, feature_id: i32) -> Option<EValue> {
        match feature_id {
            1 => self.name.clone().map(EValue::EString),
            2 => self.best_friend.clone().map(EValue::EObject),
            _ => Some(EValue::Null),
        }
    }

    fn e_set(&mut self, feature_id: i32, value: EValue) -> Result<(), String> {
        match (feature_id, value) {
            (1, EValue::EString(s)) => {
                self.name = Some(s);
                Ok(())
            }
            (2, EValue::EObject(obj)) => {
                self.best_friend = Some(obj);
                Ok(())
            }
            _ => Err("Invalid feature ID or incorrectly typed EValue".to_string()),
        }
    }

    fn e_container(&self) -> Option<Rc<RefCell<dyn EObject>>> {
        None
    }
}


fn main() {
    println!("--- Setting up Ecore Meta-Model ---\n");
    
    // --- Setup Meta Model ---
    let mut person_class = EClass::new(String::from("Person"));
    let name_attr = EFeature::new_attribute(String::from("name"), 1);
    let friend_ref = EFeature::new_reference(String::from("bestFriend"), 2, false);
    
    person_class.add_feature(name_attr);
    person_class.add_feature(friend_ref);
    let shared_person_class = Rc::new(RefCell::new(person_class));

    
    println!("--- Instantiating Models ---\n");

    // --- Instantiate models ---
    let mut alice = Person {
        e_class: shared_person_class.clone(),
        name: Some("Alice".to_string()),
        best_friend: None,
    };
    
    let bob_shared = Rc::new(RefCell::new(Person {
        e_class: shared_person_class.clone(),
        name: Some("Bob".to_string()),
        best_friend: None,
    }));

    println!("Alice's initially best friend: {:?}", alice.e_get(2).is_some());
    

    println!("--- Dynamic Reflection execution ---\n");
    
    // Dynamically set Alice's best friend to Bob using `e_set` generically!
    let _ = alice.e_set(2, EValue::EObject(bob_shared.clone()));

    // Dynamically fetch it out!
    if let Some(EValue::EObject(friend)) = alice.e_get(2) {
        // Now 'friend' is a generic Boxed `dyn EObject`
        if let Some(EValue::EString(friends_name)) = friend.borrow().e_get(1) {
            println!("SUCCESS: Alice's best friend is dynamically found as: {}", friends_name); 
        }
    } else {
        println!("FAIL: Could not locate Alice's best friend.");
    }
}
