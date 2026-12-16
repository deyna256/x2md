- A class declaration<sup>2</sup>  
  – Syntax:  

    ```csharp
    class [name of class]
    {
        [body of the class]
    }
    ```

  – All code between opening `{` and closing `}` is the *body* of the class named by the `class [name of class]` statement  
- A method declaration  
  – A collection of instructions with a name  
  – Can be used by typing its name  
  – A method is similar to a paragraph, in that it can contain multiple statements, and a class is similar to a chapter, in that it can have multiple methods within its body.  
  – A C# program requires a method called `Main`, and, in our example, is followed by empty parentheses (we will get to those later, but they’re required)  
  – Just like the class declaration, the body of the method beings with `{` and ends with `}`  
- A statement inside the body of the method: `Console.WriteLine("Hello, world!");` *// I'm an in-line comment.*  
  – This is the part of the program that actually “does something”: It displays a line of text to the console:  
  – This statement contains a class name (`Console`), followed by a method name (`WriteLine`). It calls the `WriteLine` method in the `Console` class.  

  – The **argument** to the `WriteLine` method is the text “Hello, world!”, which is in parentheses after the name of the method. This is the text that gets printed in the console: The `WriteLine` method (which is in the standard library) takes an argument and prints it to the console.  
  – Note that the argument to `WriteLine` is inside double-quotes. This means it is a **string**, i.e. textual data, not a piece of C# code. The quotes are required in order to distinguish between text and code.  
  – A statement *must* end in a semicolon (the class header and method header are not statements)  
- An in-line comment: All the text from the `//` to the end of the line is considered a comment, and is ignored by the C# compiler.

<sup>2</sup> We use the notation […] to denote what “should” be there, but this is just a place holder: you are not supposed to *actually* have the braces in the code.

## Rules of C# Syntax

- Each statement must end in a semicolon (`;`), except for some statements that we will study in the future that contains opening `{` and closing `}`, that do not end in a `;`.  
  – Note that class and method declarations, as well as comments, are not statements and hence do not need to ends with a `;`. Typically, a method *contains* some statements, but it is not a statement.  
- All words are case-sensitive  
  – A class named `Program` is not the same as one named `program`  
  – A method named `writeline` is not the same as one named `WriteLine`  
- Braces and parentheses must always be matched  
  – Once you start a class or method definition with `{`, you must end it with `}`  
- Whitespace has *almost* no meaning  
  – “Whitespaces” refer to spaces (sometimes denoted “ ”, “␣” or “⌴”), [tabs](https://en.wikipedia.org/wiki/Tab_key#Tab_characters) (which consists in 4 spaces), and newlines (sometimes denoted “↵”, “↩” or “⏎”)  
  – There must be at least 1 space between words  
  – Other than that, spaces and new lines are just to help humans read the code  
  – Spaces are counted exactly if they are inside string data, e.g. `"Hello      world!"` is different from `"Hello world!"`  
