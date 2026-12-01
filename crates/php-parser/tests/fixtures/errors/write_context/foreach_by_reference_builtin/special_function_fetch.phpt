===source===
<?php
foreach (strlen($a)[0] as &$v) {}
===errors===
Cannot use result of built-in function in write context
===php_error===
PHP Fatal error:  Cannot use result of built-in function in write context in Standard input code on line 2
===ast===
{
  "stmts": [
    {
      "kind": {
        "Foreach": {
          "expr": {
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
                              "start": 15,
                              "end": 21
                            }
                          }
                        },
                        "span": {
                          "start": 15,
                          "end": 21
                        }
                      },
                      "args": [
                        {
                          "name": null,
                          "kind": {
                            "Value": {
                              "kind": {
                                "Variable": "a"
                              },
                              "span": {
                                "start": 22,
                                "end": 24
                              }
                            }
                          },
                          "span": {
                            "start": 22,
                            "end": 24
                          }
                        }
                      ]
                    }
                  },
                  "span": {
                    "start": 15,
                    "end": 25
                  }
                },
                "index": {
                  "kind": {
                    "Int": 0
                  },
                  "span": {
                    "start": 26,
                    "end": 27
                  }
                }
              }
            },
            "span": {
              "start": 15,
              "end": 28
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 33,
              "end": 35
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 32,
            "end": 33
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 37,
              "end": 39
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 39
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 39
  }
}
