use std::ptr;
// struct names have to be capitalized
struct Node {
    data: i32,
    next: *mut Node, // C style: Node* next;, mut means we can change it
}

struct Queue {
    front: *mut Node,
    rear: *mut Node,
}

impl Queue {
    fn new() -> Self {
        Self { 
            front: ptr::null_mut(), 
            rear: ptr::null_mut() 
        }
    }
    
    fn enqueue(&mut self, value: i32) {
        // Create a heap-allocated Node and get a raw pointer to it
        let new_node = Box::into_raw(Box::new(Node { 
            data: value, 
            next: ptr::null_mut() 
        }));

        // have to use a method for null
        if self.rear.is_null() {
            self.front = new_node;
        } else {
            unsafe {
                (*self.rear).next = new_node;
            }
        }
        self.rear = new_node;
    }

    fn dequeue(&mut self) -> Option<i32> {
        if self.front.is_null() {
            return None;
        }
        unsafe {
            // Take ownership back from the raw pointer to let Box drop it
            let front_node = Box::from_raw(self.front);
            self.front = front_node.next;
            
            if self.front.is_null() {
                self.rear = ptr::null_mut();
            }
            Some(front_node.data)
        }
    }
    // function names have to be snake_case
    fn is_empty(&self) -> bool {
        self.front.is_null()
    }
    fn get_front(&self) -> Option<i32> {
        if self.front.is_null() {
            None
        } else {
            Some(unsafe { (*self.front).data })
        }
    }
    fn clear(&mut self) {
        while !self.front.is_null() {
            let front_node = unsafe { Box::from_raw(self.front) };
            self.front = front_node.next;
        }
        self.rear = std::ptr::null_mut();
    }
}
impl Drop for Queue {
        fn drop(&mut self) {
            self.clear();
        }
    }
struct Stack {
    top: *mut Node,
}

impl Stack {
    fn new() -> Self {
        Self { top: ptr::null_mut() }
    }

    fn push(&mut self, value: i32) {
        let new_node = Box::new(Node { data: value, next: ptr::null_mut() });
        let new_node_ptr = Box::into_raw(new_node);
        unsafe {
            (*new_node_ptr).next = self.top;
        }
        self.top = new_node_ptr;
    }
    fn pop(&mut self) -> Option<i32> {
        if self.top.is_null() {
            return None;
        }
        let top_node = unsafe { Box::from_raw(self.top) };
        self.top = top_node.next;
        Some(top_node.data)
    }
    fn is_empty(&self) -> bool {
        self.top.is_null()
    }
    fn peek(&self) -> Option<i32> {
        if self.top.is_null() {
            None
        } else {
            Some(unsafe { (*self.top).data })
        }
    }
    fn clear(&mut self) {
        while !self.top.is_null() {
            let top_node = unsafe { Box::from_raw(self.top) };
            self.top = top_node.next;
        }
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        self.clear();
    }
}

fn main() {
    // Test the queue and stack implementations
	let mut queue1 = Queue::new();
    let mut stack1 = Stack::new();

    // Since they are kinda opposites in terms of how they work, we can test them together
    // The resulting output should be opposite of each other
    queue1.enqueue(1);
    queue1.enqueue(2);
    queue1.enqueue(3);
    stack1.push(1);
    stack1.push(2);
    stack1.push(3);
    println!("Queue front: {:?}", queue1.get_front().unwrap_or_else(|| panic!("Queue is empty"))); // Should print 1
    println!("Stack top: {:?}", stack1.peek().unwrap_or_else(|| panic!("Stack is empty"))); // Should print 3
    // Test dequeue and pop
    println!("Dequeue from queue: {:?}", queue1.dequeue().unwrap_or_else(|| panic!("Queue is empty"))); // Should print 1
    println!("Pop from stack: {:?}", stack1.pop().unwrap_or_else(|| panic!("Stack is empty"))); // Should print 3
    // Test is_empty
    println!("Is queue empty? {:?}", queue1.is_empty()); // Should print false
    println!("Is stack empty? {:?}", stack1.is_empty()); // Should print false
    // Print all elements in the queue and stack

    // Should print out 2 3, original values were 1 2 3, but we dequeued 1
    while !queue1.is_empty() {
        println!("Queue dequeue: {:?}", queue1.dequeue().unwrap_or_else(|| panic!("Queue is empty")));
    }
    // Should print out 2 1, original values were 3 2 1, but we popped 3
    while !stack1.is_empty() {
        println!("Stack pop: {:?}", stack1.pop().unwrap_or_else(|| panic!("Stack is empty")));
    }
    // Final test of is_empty after clearing
    println!("Is queue empty after clearing? {:?}", queue1.is_empty()); // Should print true
    println!("Is stack empty after clearing? {:?}", stack1.is_empty()); // Should print true
}

