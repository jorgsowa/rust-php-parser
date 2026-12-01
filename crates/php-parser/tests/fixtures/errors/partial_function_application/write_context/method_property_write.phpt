===source===
<?php
$o->m(?)->p = 1;
===errors <=8.5===
'partial function application' requires PHP 8.6 or higher
Cannot use result of built-in function in write context
===errors >=8.6===
Cannot use result of built-in function in write context
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected '?' in Standard input code on line 2
===php_error 8.0-8.5===
PHP Parse error:  syntax error, unexpected token "?" in Standard input code on line 2
===php_error >=8.6===
PHP Fatal error:  Cannot use result of built-in function in write context in Standard input code on line 2
===ast===
{
  "stmts": [
    {
      "kind": {
        "Expression": {
          "kind": {
            "Assign": {
              "target": {
                "kind": {
                  "PropertyAccess": {
                    "object": {
                      "kind": {
                        "MethodCall": {
                          "object": {
                            "kind": {
                              "Variable": "o"
                            },
                            "span": {
                              "start": 6,
                              "end": 8
                            }
                          },
                          "method": {
                            "kind": {
                              "Identifier": "m"
                            },
                            "span": {
                              "start": 10,
                              "end": 11
                            }
                          },
                          "args": [
                            {
                              "name": null,
                              "kind": "Placeholder",
                              "span": {
                                "start": 12,
                                "end": 13
                              }
                            }
                          ]
                        }
                      },
                      "span": {
                        "start": 6,
                        "end": 14
                      }
                    },
                    "property": {
                      "kind": {
                        "Identifier": "p"
                      },
                      "span": {
                        "start": 16,
                        "end": 17
                      }
                    }
                  }
                },
                "span": {
                  "start": 6,
                  "end": 17
                }
              },
              "op": "Assign",
              "value": {
                "kind": {
                  "Int": 1
                },
                "span": {
                  "start": 20,
                  "end": 21
                }
              }
            }
          },
          "span": {
            "start": 6,
            "end": 21
          }
        }
      },
      "span": {
        "start": 6,
        "end": 22
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 22
  }
}
