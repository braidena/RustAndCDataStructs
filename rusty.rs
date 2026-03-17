struct MyStrut {
	name: String,
}
// Impl is short for implementation
impl MyStruct {
	fn new(name: &str) -> Self {
		Self { name: name.to_string() }
	}

	fn greet(&self) {
		println!("Hello from {}!", self.name);
	}
}

fn main() {
	let s = MyStruct::new("MyStruct");
	s.greet();
}

