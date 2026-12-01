===source===
<?php
sort(f(...)[0]);
===errors <=8.0===
'first-class callable syntax' requires PHP 8.1 or higher
Cannot use result of built-in function in write context
===errors >=8.1===
Cannot use result of built-in function in write context
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected ')' in Standard input code on line 2
===php_error 8.0===
PHP Parse error:  syntax error, unexpected token ")" in Standard input code on line 2
===php_error >=8.1===
PHP Fatal error:  Cannot use result of built-in function in write context in Standard input code on line 2
===ast===
{
  "stmts": [
    {
      "kind": {
        "Expression": {
          "kind": {
            "FunctionCall": {
              "name": {
                "kind": {
                  "Name": {
                    "parts": [
                      "sort"
                    ],
                    "kind": "Unqualified",
                    "span": {
                      "start": 6,
                      "end": 10
                    }
                  }
                },
                "span": {
                  "start": 6,
                  "end": 10
                }
              },
              "args": [
                {
                  "name": null,
                  "kind": {
                    "Value": {
                      "kind": {
                        "ArrayAccess": {
                          "array": {
                            "kind": {
                              "CallableCreate": {
                                "kind": {
                                  "Function": {
                                    "kind": {
                                      "Name": {
                                        "parts": [
                                          "f"
                                        ],
                                        "kind": "Unqualified",
                                        "span": {
                                          "start": 11,
                                          "end": 12
                                        }
                                      }
                                    },
                                    "span": {
                                      "start": 11,
                                      "end": 12
                                    }
                                  }
                                }
                              }
                            },
                            "span": {
                              "start": 11,
                              "end": 17
                            }
                          },
                          "index": {
                            "kind": {
                              "Int": 0
                            },
                            "span": {
                              "start": 18,
                              "end": 19
                            }
                          }
                        }
                      },
                      "span": {
                        "start": 11,
                        "end": 20
                      }
                    }
                  },
                  "span": {
                    "start": 11,
                    "end": 20
                  }
                }
              ]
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
