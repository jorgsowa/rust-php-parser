===source===
<?php
interface I { #[\Override] const X = 1; }
===errors <=7.4===
missing closing '}'
===errors 8.3-8.4===
Attribute "Override" cannot target class constant (allowed targets: method)
===errors 8.5===
Attribute "Override" cannot target class constant (allowed targets: method, property)
===errors >=8.6===
I::X has #[\Override] attribute, but no matching parent constant exists
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected end of file, expecting function (T_FUNCTION) or const (T_CONST) in Standard input code on line 2
===php_error 8.3-8.4===
PHP Fatal error:  Attribute "Override" cannot target class constant (allowed targets: method) in Standard input code on line 2
===php_error 8.5===
PHP Fatal error:  Attribute "Override" cannot target class constant (allowed targets: method, property) in Standard input code on line 2
===php_error >=8.6===
PHP Fatal error:  I::X has #[\Override] attribute, but no matching parent constant exists in Standard input code on line 2
===ast <=7.4===
{
  "stmts": [
    {
      "kind": {
        "Interface": {
          "name": {
            "name": "I",
            "span": {
              "start": 16,
              "end": 17
            }
          },
          "extends": [],
          "members": [],
          "attributes": []
        }
      },
      "span": {
        "start": 6,
        "end": 19
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 19
  }
}
===ast >=8.0===
{
  "stmts": [
    {
      "kind": {
        "Interface": {
          "name": {
            "name": "I",
            "span": {
              "start": 16,
              "end": 17
            }
          },
          "extends": [],
          "members": [
            {
              "kind": {
                "ClassConst": {
                  "name": {
                    "name": "X",
                    "span": {
                      "start": 39,
                      "end": 40
                    }
                  },
                  "value": {
                    "kind": {
                      "Int": 1
                    },
                    "span": {
                      "start": 43,
                      "end": 44
                    }
                  },
                  "attributes": [
                    {
                      "name": {
                        "parts": [
                          "Override"
                        ],
                        "kind": "FullyQualified",
                        "span": {
                          "start": 22,
                          "end": 31
                        }
                      },
                      "args": [],
                      "span": {
                        "start": 22,
                        "end": 31
                      }
                    }
                  ]
                }
              },
              "span": {
                "start": 20,
                "end": 45
              }
            }
          ],
          "attributes": []
        }
      },
      "span": {
        "start": 6,
        "end": 47
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 47
  }
}
