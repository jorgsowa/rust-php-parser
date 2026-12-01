===source===
<?php
sort(strlen(?)[0]);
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
                              "FunctionCall": {
                                "name": {
                                  "kind": {
                                    "Name": {
                                      "parts": [
                                        "strlen"
                                      ],
                                      "kind": "Unqualified",
                                      "span": {
                                        "start": 11,
                                        "end": 17
                                      }
                                    }
                                  },
                                  "span": {
                                    "start": 11,
                                    "end": 17
                                  }
                                },
                                "args": [
                                  {
                                    "name": null,
                                    "kind": "Placeholder",
                                    "span": {
                                      "start": 18,
                                      "end": 19
                                    }
                                  }
                                ]
                              }
                            },
                            "span": {
                              "start": 11,
                              "end": 20
                            }
                          },
                          "index": {
                            "kind": {
                              "Int": 0
                            },
                            "span": {
                              "start": 21,
                              "end": 22
                            }
                          }
                        }
                      },
                      "span": {
                        "start": 11,
                        "end": 23
                      }
                    }
                  },
                  "span": {
                    "start": 11,
                    "end": 23
                  }
                }
              ]
            }
          },
          "span": {
            "start": 6,
            "end": 24
          }
        }
      },
      "span": {
        "start": 6,
        "end": 25
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 25
  }
}
