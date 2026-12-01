===source===
<?php
foreach (clone($a)->p as &$v) {}
===errors >=8.5===
Cannot use result of built-in function in write context
===php_error >=8.5===
PHP Fatal error:  Cannot use result of built-in function in write context in Standard input code on line 2
===ast===
{
  "stmts": [
    {
      "kind": {
        "Foreach": {
          "expr": {
            "kind": {
              "Clone": {
                "kind": {
                  "PropertyAccess": {
                    "object": {
                      "kind": {
                        "Parenthesized": {
                          "kind": {
                            "Variable": "a"
                          },
                          "span": {
                            "start": 21,
                            "end": 23
                          }
                        }
                      },
                      "span": {
                        "start": 20,
                        "end": 24
                      }
                    },
                    "property": {
                      "kind": {
                        "Identifier": "p"
                      },
                      "span": {
                        "start": 26,
                        "end": 27
                      }
                    }
                  }
                },
                "span": {
                  "start": 20,
                  "end": 27
                }
              }
            },
            "span": {
              "start": 15,
              "end": 27
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 32,
              "end": 34
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 31,
            "end": 32
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 36,
              "end": 38
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 38
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 38
  }
}
