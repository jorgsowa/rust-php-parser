===source===
<?php
foreach (str_contains($a, $b)[0] as &$v) {}
===errors >=8.6===
Cannot use result of built-in function in write context
===php_error >=8.6===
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
                              "str_contains"
                            ],
                            "kind": "Unqualified",
                            "span": {
                              "start": 15,
                              "end": 27
                            }
                          }
                        },
                        "span": {
                          "start": 15,
                          "end": 27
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
                                "start": 28,
                                "end": 30
                              }
                            }
                          },
                          "span": {
                            "start": 28,
                            "end": 30
                          }
                        },
                        {
                          "name": null,
                          "kind": {
                            "Value": {
                              "kind": {
                                "Variable": "b"
                              },
                              "span": {
                                "start": 32,
                                "end": 34
                              }
                            }
                          },
                          "span": {
                            "start": 32,
                            "end": 34
                          }
                        }
                      ]
                    }
                  },
                  "span": {
                    "start": 15,
                    "end": 35
                  }
                },
                "index": {
                  "kind": {
                    "Int": 0
                  },
                  "span": {
                    "start": 36,
                    "end": 37
                  }
                }
              }
            },
            "span": {
              "start": 15,
              "end": 38
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 43,
              "end": 45
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 42,
            "end": 43
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 47,
              "end": 49
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 49
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 49
  }
}
