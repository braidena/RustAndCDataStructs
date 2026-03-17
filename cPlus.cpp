#include <iostream>
#include <string>

// Node class for both stack and queue
struct Node
{
    int data;
    Node* next;
};


class queue {
private:
    Node* front;
    Node* rear;
public:
    // Constructor and destructor
    queue() : front(nullptr), rear(nullptr) {}
    ~queue() { clear(); }

    void enqueue(int value);
    int dequeue();
    // Const means that the function is read only and cannot modify any variables of this class
    bool isEmpty() const;
    int getFront() const;
    void clear();
};

// The queue:: specifies that the function belongs to the queue class
void queue::enqueue(int value) {
    Node* newNode = new Node{ value, nullptr };
    if (rear) {
        // rear->next is the same as rear.next in Java
        rear->next = newNode;
    }
    rear = newNode;
    if (!front) {
        front = rear;
    }
}

int queue::dequeue() {
    if (isEmpty()) {
        std::cout << "Queue is empty!" << std::endl;
        return 0;
    }
    Node* temp = front;
    int value = temp->data;
    front = front->next;
    // Delete cause we have to manage memory ourselves 
    delete temp;
    if (!front) {
        rear = nullptr;
    }
    return value;
}

bool queue::isEmpty() const {
    return front == nullptr;
}

int queue::getFront() const {
    if (isEmpty()) {
        std::cout << "Queue is empty!" << std::endl;
        return 0;
    }
    return front->data;
}

void queue::clear() {
    while (!isEmpty()) {
        dequeue();
    }
}

class stack {
private:
    Node* top;
public:
    // Constructor and destructor
    stack() : top(nullptr) {}
    ~stack() { clear(); }

    void clear();
    void push(int value);
    int pop();
    bool isEmpty() const;
    int peek() const;
};


void stack::clear() {
    while (!isEmpty()) {
        pop();
    }
}

void stack::push(int value) {
    Node* newNode = new Node{ value, top };
    top = newNode;
}

int stack::pop() {
    if (isEmpty()) {
        std::cout << "Stack is empty!" << std::endl;
        return 0;
    }
    Node* temp = top;
    int value = temp->data;
    top = top->next;
    delete temp;
    return value;
}

bool stack::isEmpty() const {
    return top == nullptr;
}

int stack::peek() const {
    if (isEmpty()) {
        std::cout << "Stack is empty!" << std::endl;
        return 0;
    }
    return top->data;
}

int main() {
    // Test the queue and stack implementations
	queue queue1;
	stack stack1;
    // Since they are kinda opposites in terms of how they work, we can test them together
    // The resulting output should be opposite of each other
    queue1.enqueue(1);
    queue1.enqueue(2);
    queue1.enqueue(3);
    stack1.push(1);
    stack1.push(2);
    stack1.push(3);
    std::cout << "Queue front: " << queue1.getFront() << std::endl; // Should print 1
    std::cout << "Stack top: " << stack1.peek() << std::endl; // Should print 3
    // Test dequeue and pop
    std::cout << "Dequeue from queue: " << queue1.dequeue() << std::endl; // Should print 1
    std::cout << "Pop from stack: " << stack1.pop() << std::endl; // Should print 3
    // Test isEmpty
    std::cout << "Is queue empty? " << (queue1.isEmpty() ? "Yes" : "No") << std::endl; // Should print No
    std::cout << "Is stack empty? " << (stack1.isEmpty() ? "Yes" : "No") << std::endl; // Should print No
    // Print all elements in queue and stack

    // Should print out 2 3, original values were 1 2 3 but we dequeued 1
    std::cout << "Remaining elements in queue: ";
    while (!queue1.isEmpty()) {
        std::cout << queue1.dequeue() << " ";
    }
    std::cout << std::endl;

    // Should print out 2 1, original values were 3 2 1 but we popped 3
    std::cout << "Remaining elements in stack: ";
    while (!stack1.isEmpty()) {
        std::cout << stack1.pop() << " ";
    }
    std::cout << std::endl;
    
    // Final test of isEmpty after clearing
    std::cout << "Is queue empty after clearing? " << (queue1.isEmpty() ? "Yes" : "No") << std::endl; // Should print Yes
    std::cout << "Is stack empty after clearing? " << (stack1.isEmpty() ? "Yes" : "No") << std::endl; // Should print Yes
    
	return 0;
}


