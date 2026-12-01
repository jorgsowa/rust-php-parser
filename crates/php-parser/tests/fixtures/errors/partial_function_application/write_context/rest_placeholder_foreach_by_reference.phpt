===source===
<?php
foreach (f(1, ...) as &$v) {}
===errors <=8.5===
'partial function application' requires PHP 8.6 or higher
Cannot use result of built-in function in write context
===errors >=8.6===
Cannot use result of built-in function in write context
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected ')' in Standard input code on line 2
===php_error 8.0-8.5===
PHP Parse error:  syntax error, unexpected token ")" in Standard input code on line 2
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
                        "f"
                      ],
                      "kind": "Unqualified",
                      "span": {
                        "start": 15,
                        "end": 16
                      }
                    }
                  },
                  "span": {
                    "start": 15,
                    "end": 16
                  }
                },
                "args": [
                  {
                    "name": null,
                    "kind": {
                      "Value": {
                        "kind": {
                          "Int": 1
                        },
                        "span": {
                          "start": 17,
                          "end": 18
                        }
                      }
                    },
                    "span": {
                      "start": 17,
                      "end": 18
                    }
                  },
                  {
                    "name": null,
                    "kind": "SpreadPlaceholder",
                    "span": {
                      "start": 20,
                      "end": 23
                    }
                  }
                ]
              }
            },
            "span": {
              "start": 15,
              "end": 24
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 29,
              "end": 31
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 28,
            "end": 29
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 33,
              "end": 35
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 35
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 35
  }
}
