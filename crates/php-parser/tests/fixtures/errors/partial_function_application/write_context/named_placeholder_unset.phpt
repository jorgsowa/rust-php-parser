===source===
<?php
unset(f(a: ?)[0]);
===errors <=7.4===
'named arguments' requires PHP 8.0 or higher
'partial function application' requires PHP 8.6 or higher
Cannot use result of built-in function in write context
===errors 8.0-8.5===
'partial function application' requires PHP 8.6 or higher
Cannot use result of built-in function in write context
===errors >=8.6===
Cannot use result of built-in function in write context
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected ':', expecting ')' in Standard input code on line 2
===php_error 8.0-8.5===
PHP Parse error:  syntax error, unexpected token "?" in Standard input code on line 2
===php_error >=8.6===
PHP Fatal error:  Cannot use result of built-in function in write context in Standard input code on line 2
===ast===
{
  "stmts": [
    {
      "kind": {
        "Unset": [
          {
            "kind": {
              "ArrayAccess": {
                "array": {
                  "kind": {
                    "FunctionCall": {
                      "name": {
                        "kind": {
                          "Name": {
                            "parts": [
                              "f"
                            ],
                            "kind": "Unqualified",
                            "span": {
                              "start": 12,
                              "end": 13
                            }
                          }
                        },
                        "span": {
                          "start": 12,
                          "end": 13
                        }
                      },
                      "args": [
                        {
                          "name": {
                            "parts": [
                              "a"
                            ],
                            "kind": "Unqualified",
                            "span": {
                              "start": 14,
                              "end": 15
                            }
                          },
                          "kind": "Placeholder",
                          "span": {
                            "start": 14,
                            "end": 18
                          }
                        }
                      ]
                    }
                  },
                  "span": {
                    "start": 12,
                    "end": 19
                  }
                },
                "index": {
                  "kind": {
                    "Int": 0
                  },
                  "span": {
                    "start": 20,
                    "end": 21
                  }
                }
              }
            },
            "span": {
              "start": 12,
              "end": 22
            }
          }
        ]
      },
      "span": {
        "start": 6,
        "end": 24
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 24
  }
}
