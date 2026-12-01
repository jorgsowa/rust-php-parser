===source===
<?php
class A { #[\Override] function f() {} function __toString(): string { return ""; } }
class B implements I { #[\Override] function f() {} }
class C { use T; #[\Override] function f() {} }
trait T { #[\Override] function f() {} }
class D extends Unknown { #[\Override] function f() {} }
interface J extends K { #[\Override] function f(); }
===errors <=7.4===
expected class member, found 'class'
missing closing '}'
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected 'class' (T_CLASS), expecting function (T_FUNCTION) or const (T_CONST) in Standard input code on line 3
===ast <=7.4===
{
  "stmts": [
    {
      "kind": {
        "Class": {
          "name": {
            "name": "A",
            "span": {
              "start": 12,
              "end": 13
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
        "start": 6,
        "end": 315
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 315
  }
}
===ast >=8.0===
{
  "stmts": [
    {
      "kind": {
        "Class": {
          "name": {
            "name": "A",
            "span": {
              "start": 12,
              "end": 13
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
                      "start": 38,
                      "end": 39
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
                          "start": 18,
                          "end": 27
                        }
                      },
                      "args": [],
                      "span": {
                        "start": 18,
                        "end": 27
                      }
                    }
                  ]
                }
              },
              "span": {
                "start": 16,
                "end": 44
              }
            },
            {
              "kind": {
                "Method": {
                  "name": {
                    "name": "__toString",
                    "span": {
                      "start": 54,
                      "end": 64
                    }
                  },
                  "by_ref": false,
                  "params": [],
                  "return_type": {
                    "kind": {
                      "Named": {
                        "parts": [
                          "string"
                        ],
                        "kind": "Unqualified",
                        "span": {
                          "start": 68,
                          "end": 74
                        }
                      }
                    },
                    "span": {
                      "start": 68,
                      "end": 74
                    }
                  },
                  "body": [
                    {
                      "kind": {
                        "Return": {
                          "kind": {
                            "String": ""
                          },
                          "span": {
                            "start": 84,
                            "end": 86
                          }
                        }
                      },
                      "span": {
                        "start": 77,
                        "end": 87
                      }
                    }
                  ],
                  "attributes": []
                }
              },
              "span": {
                "start": 45,
                "end": 89
              }
            }
          ],
          "attributes": []
        }
      },
      "span": {
        "start": 6,
        "end": 91
      }
    },
    {
      "kind": {
        "Class": {
          "name": {
            "name": "B",
            "span": {
              "start": 98,
              "end": 99
            }
          },
          "modifiers": {
            "is_abstract": false,
            "is_final": false,
            "is_readonly": false
          },
          "extends": null,
          "implements": [
            {
              "parts": [
                "I"
              ],
              "kind": "Unqualified",
              "span": {
                "start": 111,
                "end": 112
              }
            }
          ],
          "members": [
            {
              "kind": {
                "Method": {
                  "name": {
                    "name": "f",
                    "span": {
                      "start": 137,
                      "end": 138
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
                          "start": 117,
                          "end": 126
                        }
                      },
                      "args": [],
                      "span": {
                        "start": 117,
                        "end": 126
                      }
                    }
                  ]
                }
              },
              "span": {
                "start": 115,
                "end": 143
              }
            }
          ],
          "attributes": []
        }
      },
      "span": {
        "start": 92,
        "end": 145
      }
    },
    {
      "kind": {
        "Class": {
          "name": {
            "name": "C",
            "span": {
              "start": 152,
              "end": 153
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
                "TraitUse": {
                  "traits": [
                    {
                      "parts": [
                        "T"
                      ],
                      "kind": "Unqualified",
                      "span": {
                        "start": 160,
                        "end": 161
                      }
                    }
                  ],
                  "adaptations": []
                }
              },
              "span": {
                "start": 156,
                "end": 162
              }
            },
            {
              "kind": {
                "Method": {
                  "name": {
                    "name": "f",
                    "span": {
                      "start": 185,
                      "end": 186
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
                          "start": 165,
                          "end": 174
                        }
                      },
                      "args": [],
                      "span": {
                        "start": 165,
                        "end": 174
                      }
                    }
                  ]
                }
              },
              "span": {
                "start": 163,
                "end": 191
              }
            }
          ],
          "attributes": []
        }
      },
      "span": {
        "start": 146,
        "end": 193
      }
    },
    {
      "kind": {
        "Trait": {
          "name": {
            "name": "T",
            "span": {
              "start": 200,
              "end": 201
            }
          },
          "members": [
            {
              "kind": {
                "Method": {
                  "name": {
                    "name": "f",
                    "span": {
                      "start": 226,
                      "end": 227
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
                          "start": 206,
                          "end": 215
                        }
                      },
                      "args": [],
                      "span": {
                        "start": 206,
                        "end": 215
                      }
                    }
                  ]
                }
              },
              "span": {
                "start": 204,
                "end": 232
              }
            }
          ],
          "attributes": []
        }
      },
      "span": {
        "start": 194,
        "end": 234
      }
    },
    {
      "kind": {
        "Class": {
          "name": {
            "name": "D",
            "span": {
              "start": 241,
              "end": 242
            }
          },
          "modifiers": {
            "is_abstract": false,
            "is_final": false,
            "is_readonly": false
          },
          "extends": {
            "parts": [
              "Unknown"
            ],
            "kind": "Unqualified",
            "span": {
              "start": 251,
              "end": 258
            }
          },
          "implements": [],
          "members": [
            {
              "kind": {
                "Method": {
                  "name": {
                    "name": "f",
                    "span": {
                      "start": 283,
                      "end": 284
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
                          "start": 263,
                          "end": 272
                        }
                      },
                      "args": [],
                      "span": {
                        "start": 263,
                        "end": 272
                      }
                    }
                  ]
                }
              },
              "span": {
                "start": 261,
                "end": 289
              }
            }
          ],
          "attributes": []
        }
      },
      "span": {
        "start": 235,
        "end": 291
      }
    },
    {
      "kind": {
        "Interface": {
          "name": {
            "name": "J",
            "span": {
              "start": 302,
              "end": 303
            }
          },
          "extends": [
            {
              "parts": [
                "K"
              ],
              "kind": "Unqualified",
              "span": {
                "start": 312,
                "end": 313
              }
            }
          ],
          "members": [
            {
              "kind": {
                "Method": {
                  "name": {
                    "name": "f",
                    "span": {
                      "start": 338,
                      "end": 339
                    }
                  },
                  "by_ref": false,
                  "params": [],
                  "return_type": null,
                  "body": null,
                  "attributes": [
                    {
                      "name": {
                        "parts": [
                          "Override"
                        ],
                        "kind": "FullyQualified",
                        "span": {
                          "start": 318,
                          "end": 327
                        }
                      },
                      "args": [],
                      "span": {
                        "start": 318,
                        "end": 327
                      }
                    }
                  ]
                }
              },
              "span": {
                "start": 316,
                "end": 342
              }
            }
          ],
          "attributes": []
        }
      },
      "span": {
        "start": 292,
        "end": 344
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 344
  }
}
