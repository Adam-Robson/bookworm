fn deliver_order() {}

mod back_of_house {

    // Enums aren’t very useful unless their variants are public; it would be annoying to have to
    // annotate all enum variants with  pub  in every case, so the default for enum variants is to be
    // public. Structs are often useful without their fields being public, so struct fields follow the
    // general rule of everything being private by default unless annotated with  pub .
     pub enum Appetizer {
        Soup,
        Salad,
    }


    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }

    fn fix_incorrect_order() {
        cook_order();
        super::deliver_order();
    }

    fn cook_order() {}
}

pub fn eat_at_restaurant() {
    // Order a breakfast in the summer with Rye toast.
    let mut meal = back_of_house::Breakfast::summer("Rye");
    // Change our mind about what bread we'd like.
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast, please.", meal.toast);

    // The seasonal fruit is private, so we can't access it directly.
    // This line would cause an error because seasonal_fruit is private.
    // meal.seasonal_fruit = String::from("blueberries");

}



mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}

        pub fn seat_at_table() {}
    }

    mod serving {
        fn take_order() {}

        fn serve_order() {}

        fn take_payment() {}
    }

    pub fn eat_at_restaurant() {
        // absolute path
        crate::front_of_house::hosting::add_to_waitlist();

        // relative path
        hosting::add_to_waitlist();

    }
}

// Module Tree:

// crate
//  └── front_of_house
//      ├── hosting
//      │   ├── add_to_waitlist
//      │   └── seat_at_table
//      └── serving
//         ├── take_order
//         ├── serve_order
//         └── take_payment



// 2026 Boilerplate for the cargo new <project> command

// pub fn add(left: u64, right: u64) -> u64 {
//     left + right
// }

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn it_works() {
//         let result = add(2, 2);
//         assert_eq!(result, 4);
//     }
// }
