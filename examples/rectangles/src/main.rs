// Structs

// This program takes the width and height of a rectangle and calculates its area.

fn main() {
    let width1 = 30;
    let height1 = 50;

    println!(
        "The area of the rectangle is {} square pixels.",
        area(width1, height1)
    );
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}

// The above succeeds in finding the area of a rectangle by calling
// the area function with the dimensions, but it is not clear anywhere
// in our program that the parameters are related, and it would be
// more manageable to group width and height together.

// The following is another version of our program that uses tuples.

// In one way, this program is better. Tuples let us add a bit of structure,
// and we’re now passing just one argument. But in another way, this version
// is less clear: Tuples don’t name their elements, so we have to index
// into the parts of the tuple, making our calculation less obvious.

fn main() {
    let rect1 = (30, 50);

    println!(
        "The area of the rectangle is {} square pixels.",
        area(rect1)
    );
}

fn area(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

// The tuple version works, but has limitations!
// Tuples do not give us meaningful labels for the elements.
// It would be much better to have named fields for the dimensions.
// It would make the source code less error-prone.

// Let's use structs to add meaning by labeling the data.

struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}

// Here, we’ve defined a struct and named it Rectangle.

// Inside the curly brackets, we defined the fields as width and height,
// both of which have type u32. Then, in main, we created a particular
// instance of Rectangle that has a width of 30 and a height of 50.

// Our area function is now defined with one parameter, which we’ve
// named rectangle, whose type is an immutable borrow of a struct Rectangle
// instance.

// In order to allow main to retain ownership of the Rectangle instance, we borrow it.
// We use the & in the function signature AND where we call the function.

// The area function accesses the width and height fields of the Rectangle instance
// Note: accessing fields of a borrowed struct instance does not move the field values

// Because the println! macro is incapable of printing struct instances directly,
// we are introduced to the the concept of the Display and Debug traits,
// which can be used to format and print struct instances in a human-readable way.

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("rect1 is {:?}", rect1);
    // println!("rect1 is {:#?}", rect1);
}

// Or we can use the dbg! macro, which prints the value along with the file and line number.
// Example:
// dbg!(&rect1);

// Method Syntax

// Let’s change the area function that has a Rectangle instance as a parameter and instead
// make an area method defined on the Rectangle struct, as shown in Listing 5-13.
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    // Associated function to create a square Rectangle instance.
    // Notice that this function does not take &self as a parameter.
    // It is an associated function rather than a method, because it
    // does not operate on an existing instance of Rectangle.
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    fn set_width(&mut self, width: u32) {
        self.width = width;
    }

    fn max(self, other: Rectangle) -> Rectangle {
        Rectangle {
            width: self.width.max(other.width),
            height: self.height.max(other.height),
        }
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };

    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

}


// To define the function within the context of Rectangle, we start
// an impl (implementation) block for Rectangle. Everything within
// this impl block will be associated with the Rectangle type.

// To call this associated function, we use the :: syntax with the
// struct name; let sq = Rectangle::square(3); is an example.
// This function is namespaced by the struct:
// The :: syntax is used for both associated functions and namespaces
// created by modules. We’ll discuss modules in Chapter 7.
