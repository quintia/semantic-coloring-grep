// JavaScript test file
function testFunction() {
    console.log("Hello from JavaScript");
    const pattern = /test.*regex/;
    
    // Tab character test: here	is	a	tab
    const tabTest = "contains\ttab\tcharacters";
    
    return {
        message: "Test complete",
        pattern: pattern,
        tab: tabTest
    };
}

// Export the function
module.exports = testFunction;

// Some literal strings for testing
const literals = [
    "literal.string",
    "another+literal",
    "normal text without regex"
];