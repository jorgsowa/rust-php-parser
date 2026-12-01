===source===
<?php
foreach (str_contains($a, $b) as &$v) {}
===errors >=8.4===
Cannot use result of built-in function in write context
===php_error >=8.4===
PHP Fatal error:  Cannot use result of built-in function in write context in Standard input code on line 2
===ast===
{
  "stmts": [
    {
      "kind": {
        "Foreach": {
          "expr": {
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
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 40,
              "end": 42
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 39,
            "end": 40
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 44,
              "end": 46
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 46
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 46
  }
}
