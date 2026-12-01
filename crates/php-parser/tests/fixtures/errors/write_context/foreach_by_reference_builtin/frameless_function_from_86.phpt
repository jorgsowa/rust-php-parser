===source===
<?php
foreach (strtolower($a) as &$v) {}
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
              "FunctionCall": {
                "name": {
                  "kind": {
                    "Name": {
                      "parts": [
                        "strtolower"
                      ],
                      "kind": "Unqualified",
                      "span": {
                        "start": 15,
                        "end": 25
                      }
                    }
                  },
                  "span": {
                    "start": 15,
                    "end": 25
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
                          "start": 26,
                          "end": 28
                        }
                      }
                    },
                    "span": {
                      "start": 26,
                      "end": 28
                    }
                  }
                ]
              }
            },
            "span": {
              "start": 15,
              "end": 29
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 34,
              "end": 36
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 33,
            "end": 34
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 38,
              "end": 40
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 40
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 40
  }
}
