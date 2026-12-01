===source===
<?php
foreach (strlen($a) as &$v) {}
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
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 30,
              "end": 32
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 29,
            "end": 30
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 34,
              "end": 36
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 36
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 36
  }
}
