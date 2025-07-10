package main

import (
	"fmt"
	"log"
)

// This is a test function
func testFunction() {
	fmt.Println("Hello world")
	log.Printf("Test message")
}

func main() {
	testFunction()
	// Another comment
	fmt.Println("Main function")
}

// Regular expression test cases
var patterns = []string{
	"test.*pattern",
	"^start",
	"end$",
	"[abc]def",
	"literal+string",
	"normal text",
}