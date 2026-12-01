===source===
<?php
[f(?)[0]] = $a;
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
                  "Array": [
                    {
                      "key": null,
                      "kind": {
                        "Value": {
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
                                            "start": 7,
                                            "end": 8
                                          }
                                        }
                                      },
                                      "span": {
                                        "start": 7,
                                        "end": 8
                                      }
                                    },
                                    "args": [
                                      {
                                        "name": null,
                                        "kind": "Placeholder",
                                        "span": {
                                          "start": 9,
                                          "end": 10
                                        }
                                      }
                                    ]
                                  }
                                },
                                "span": {
                                  "start": 7,
                                  "end": 11
                                }
                              },
                              "index": {
                                "kind": {
                                  "Int": 0
                                },
                                "span": {
                                  "start": 12,
                                  "end": 13
                                }
                              }
                            }
                          },
                          "span": {
                            "start": 7,
                            "end": 14
                          }
                        }
                      },
                      "span": {
                        "start": 7,
                        "end": 14
                      }
                    }
                  ]
                },
                "span": {
                  "start": 6,
                  "end": 15
                }
              },
              "op": "Assign",
              "value": {
                "kind": {
                  "Variable": "a"
                },
                "span": {
                  "start": 18,
                  "end": 20
                }
              }
            }
          },
          "span": {
            "start": 6,
            "end": 20
          }
        }
      },
      "span": {
        "start": 6,
        "end": 21
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 21
  }
}
