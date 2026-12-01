===source===
<?php
foreach (clone $a as &$v) {}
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
                  "Variable": "a"
                },
                "span": {
                  "start": 21,
                  "end": 23
                }
              }
            },
            "span": {
              "start": 15,
              "end": 23
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 28,
              "end": 30
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 27,
            "end": 28
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 32,
              "end": 34
            }
          }
        }
      },
      "span": {
        "start": 6,
        "end": 34
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 34
  }
}
