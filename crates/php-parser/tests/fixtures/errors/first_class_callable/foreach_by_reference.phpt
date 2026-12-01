===source===
<?php
foreach ($o->m(...) as &$v) {}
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
        "Foreach": {
          "expr": {
            "kind": {
              "CallableCreate": {
                "kind": {
                  "Method": {
                    "object": {
                      "kind": {
                        "Variable": "o"
                      },
                      "span": {
                        "start": 15,
                        "end": 17
                      }
                    },
                    "method": {
                      "kind": {
                        "Identifier": "m"
                      },
                      "span": {
                        "start": 19,
                        "end": 20
                      }
                    }
                  }
                }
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
