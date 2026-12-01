===source===
<?php
$o?->m(?);
===errors <=7.4===
'nullsafe operator (?->)' requires PHP 8.0 or higher
'partial function application' requires PHP 8.6 or higher
Cannot combine nullsafe operator with Closure creation
===errors 8.0-8.5===
'partial function application' requires PHP 8.6 or higher
Cannot combine nullsafe operator with Closure creation
===errors >=8.6===
Cannot combine nullsafe operator with Closure creation
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected '->' (T_OBJECT_OPERATOR) in Standard input code on line 2
===php_error 8.0-8.5===
PHP Parse error:  syntax error, unexpected token "?" in Standard input code on line 2
===php_error >=8.6===
PHP Fatal error:  Cannot combine nullsafe operator with Closure creation in Standard input code on line 2
===ast===
{
  "stmts": [
    {
      "kind": {
        "Expression": {
          "kind": {
            "NullsafeMethodCall": {
              "object": {
                "kind": {
                  "Variable": "o"
                },
                "span": {
                  "start": 6,
                  "end": 8
                }
              },
              "method": {
                "kind": {
                  "Identifier": "m"
                },
                "span": {
                  "start": 11,
                  "end": 12
                }
              },
              "args": [
                {
                  "name": null,
                  "kind": "Placeholder",
                  "span": {
                    "start": 13,
                    "end": 14
                  }
                }
              ]
            }
          },
          "span": {
            "start": 6,
            "end": 15
          }
        }
      },
      "span": {
        "start": 6,
        "end": 16
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 16
  }
}
