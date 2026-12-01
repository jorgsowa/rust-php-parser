===source===
<?php
if (true) { class A { #[\Override] function f() {} } }
===errors <=7.4===
missing closing '}'
===errors >=8.3===
A::f() has #[\Override] attribute, but no matching parent method exists
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected end of file, expecting function (T_FUNCTION) or const (T_CONST) in Standard input code on line 2
===php_error >=8.3===
PHP Fatal error:  A::f() has #[\Override] attribute, but no matching parent method exists in Standard input code on line 2
===ast <=7.4===
{
  "stmts": [
    {
      "kind": {
        "If": {
          "condition": {
            "kind": {
              "Bool": true
            },
            "span": {
              "start": 10,
              "end": 14
            }
          },
          "then_branch": {
            "kind": {
              "Block": [
                {
                  "kind": {
                    "Class": {
                      "name": {
                        "name": "A",
                        "span": {
                          "start": 24,
                          "end": 25
                        }
                      },
                      "modifiers": {
                        "is_abstract": false,
                        "is_final": false,
                        "is_readonly": false
                      },
                      "extends": null,
                      "implements": [],
                      "members": [],
                      "attributes": []
                    }
                  },
                  "span": {
                    "start": 18,
                    "end": 27
                  }
                }
              ]
            },
            "span": {
              "start": 16,
              "end": 27
            }
          },
          "elseif_branches": [],
          "else_branch": null
        }
      },
      "span": {
        "start": 6,
        "end": 27
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 27
  }
}
===ast >=8.0===
{
  "stmts": [
    {
      "kind": {
        "If": {
          "condition": {
            "kind": {
              "Bool": true
            },
            "span": {
              "start": 10,
              "end": 14
            }
          },
          "then_branch": {
            "kind": {
              "Block": [
                {
                  "kind": {
                    "Class": {
                      "name": {
                        "name": "A",
                        "span": {
                          "start": 24,
                          "end": 25
                        }
                      },
                      "modifiers": {
                        "is_abstract": false,
                        "is_final": false,
                        "is_readonly": false
                      },
                      "extends": null,
                      "implements": [],
                      "members": [
                        {
                          "kind": {
                            "Method": {
                              "name": {
                                "name": "f",
                                "span": {
                                  "start": 50,
                                  "end": 51
                                }
                              },
                              "by_ref": false,
                              "params": [],
                              "return_type": null,
                              "body": [],
                              "attributes": [
                                {
                                  "name": {
                                    "parts": [
                                      "Override"
                                    ],
                                    "kind": "FullyQualified",
                                    "span": {
                                      "start": 30,
                                      "end": 39
                                    }
                                  },
                                  "args": [],
                                  "span": {
                                    "start": 30,
                                    "end": 39
                                  }
                                }
                              ]
                            }
                          },
                          "span": {
                            "start": 28,
                            "end": 56
                          }
                        }
                      ],
                      "attributes": []
                    }
                  },
                  "span": {
                    "start": 18,
                    "end": 58
                  }
                }
              ]
            },
            "span": {
              "start": 16,
              "end": 60
            }
          },
          "elseif_branches": [],
          "else_branch": null
        }
      },
      "span": {
        "start": 6,
        "end": 60
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 60
  }
}
