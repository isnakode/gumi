```mermaid
flowchart

A[Source code]
B[Lexer]
C[Parser]
D[Symbol collector]

    A -->  B
    B --> |tokens| C
    C --> |AST Node| D
```