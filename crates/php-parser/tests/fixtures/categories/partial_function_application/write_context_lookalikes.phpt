===source===
<?php
$this?->m(?);
$a?->b::m(?);
g(f(?)[0]);
f(?)(1);
$x = f(?)[0];
foreach (f(?) as $v) {}
===errors <=7.4===
'nullsafe operator (?->)' requires PHP 8.0 or higher
'partial function application' requires PHP 8.6 or higher
'nullsafe operator (?->)' requires PHP 8.0 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
Cannot use result of built-in function in write context
===errors 8.0===
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
Cannot use result of built-in function in write context
===errors 8.1-8.5===
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
'partial function application' requires PHP 8.6 or higher
===php_error <=7.4===
PHP Parse error:  syntax error, unexpected '->' (T_OBJECT_OPERATOR) in Standard input code on line 2
===php_error 8.0-8.5===
PHP Parse error:  syntax error, unexpected token "?" in Standard input code on line 2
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
                  "Variable": "this"
                },
                "span": {
                  "start": 6,
                  "end": 11
                }
              },
              "method": {
                "kind": {
                  "Identifier": "m"
                },
                "span": {
                  "start": 14,
                  "end": 15
                }
              },
              "args": [
                {
                  "name": null,
                  "kind": "Placeholder",
                  "span": {
                    "start": 16,
                    "end": 17
                  }
                }
              ]
            }
          },
          "span": {
            "start": 6,
            "end": 18
          }
        }
      },
      "span": {
        "start": 6,
        "end": 19
      }
    },
    {
      "kind": {
        "Expression": {
          "kind": {
            "StaticMethodCall": {
              "class": {
                "kind": {
                  "NullsafePropertyAccess": {
                    "object": {
                      "kind": {
                        "Variable": "a"
                      },
                      "span": {
                        "start": 20,
                        "end": 22
                      }
                    },
                    "property": {
                      "kind": {
                        "Identifier": "b"
                      },
                      "span": {
                        "start": 25,
                        "end": 26
                      }
                    }
                  }
                },
                "span": {
                  "start": 20,
                  "end": 26
                }
              },
              "method": {
                "kind": {
                  "Identifier": "m"
                },
                "span": {
                  "start": 28,
                  "end": 29
                }
              },
              "args": [
                {
                  "name": null,
                  "kind": "Placeholder",
                  "span": {
                    "start": 30,
                    "end": 31
                  }
                }
              ]
            }
          },
          "span": {
            "start": 20,
            "end": 32
          }
        }
      },
      "span": {
        "start": 20,
        "end": 33
      }
    },
    {
      "kind": {
        "Expression": {
          "kind": {
            "FunctionCall": {
              "name": {
                "kind": {
                  "Name": {
                    "parts": [
                      "g"
                    ],
                    "kind": "Unqualified",
                    "span": {
                      "start": 34,
                      "end": 35
                    }
                  }
                },
                "span": {
                  "start": 34,
                  "end": 35
                }
              },
              "args": [
                {
                  "name": null,
                  "kind": {
                    "Value": {
                      "kind": {
                        "ArrayAccess": {
                          "array": {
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
                                        "start": 36,
                                        "end": 37
                                      }
                                    }
                                  },
                                  "span": {
                                    "start": 36,
                                    "end": 37
                                  }
                                },
                                "args": [
                                  {
                                    "name": null,
                                    "kind": "Placeholder",
                                    "span": {
                                      "start": 38,
                                      "end": 39
                                    }
                                  }
                                ]
                              }
                            },
                            "span": {
                              "start": 36,
                              "end": 40
                            }
                          },
                          "index": {
                            "kind": {
                              "Int": 0
                            },
                            "span": {
                              "start": 41,
                              "end": 42
                            }
                          }
                        }
                      },
                      "span": {
                        "start": 36,
                        "end": 43
                      }
                    }
                  },
                  "span": {
                    "start": 36,
                    "end": 43
                  }
                }
              ]
            }
          },
          "span": {
            "start": 34,
            "end": 44
          }
        }
      },
      "span": {
        "start": 34,
        "end": 45
      }
    },
    {
      "kind": {
        "Expression": {
          "kind": {
            "FunctionCall": {
              "name": {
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
                            "start": 46,
                            "end": 47
                          }
                        }
                      },
                      "span": {
                        "start": 46,
                        "end": 47
                      }
                    },
                    "args": [
                      {
                        "name": null,
                        "kind": "Placeholder",
                        "span": {
                          "start": 48,
                          "end": 49
                        }
                      }
                    ]
                  }
                },
                "span": {
                  "start": 46,
                  "end": 50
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
                        "start": 51,
                        "end": 52
                      }
                    }
                  },
                  "span": {
                    "start": 51,
                    "end": 52
                  }
                }
              ]
            }
          },
          "span": {
            "start": 46,
            "end": 53
          }
        }
      },
      "span": {
        "start": 46,
        "end": 54
      }
    },
    {
      "kind": {
        "Expression": {
          "kind": {
            "Assign": {
              "target": {
                "kind": {
                  "Variable": "x"
                },
                "span": {
                  "start": 55,
                  "end": 57
                }
              },
              "op": "Assign",
              "value": {
                "kind": {
                  "ArrayAccess": {
                    "array": {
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
                                  "start": 60,
                                  "end": 61
                                }
                              }
                            },
                            "span": {
                              "start": 60,
                              "end": 61
                            }
                          },
                          "args": [
                            {
                              "name": null,
                              "kind": "Placeholder",
                              "span": {
                                "start": 62,
                                "end": 63
                              }
                            }
                          ]
                        }
                      },
                      "span": {
                        "start": 60,
                        "end": 64
                      }
                    },
                    "index": {
                      "kind": {
                        "Int": 0
                      },
                      "span": {
                        "start": 65,
                        "end": 66
                      }
                    }
                  }
                },
                "span": {
                  "start": 60,
                  "end": 67
                }
              }
            }
          },
          "span": {
            "start": 55,
            "end": 67
          }
        }
      },
      "span": {
        "start": 55,
        "end": 68
      }
    },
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
                        "start": 78,
                        "end": 79
                      }
                    }
                  },
                  "span": {
                    "start": 78,
                    "end": 79
                  }
                },
                "args": [
                  {
                    "name": null,
                    "kind": "Placeholder",
                    "span": {
                      "start": 80,
                      "end": 81
                    }
                  }
                ]
              }
            },
            "span": {
              "start": 78,
              "end": 82
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 86,
              "end": 88
            }
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 90,
              "end": 92
            }
          }
        }
      },
      "span": {
        "start": 69,
        "end": 92
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 92
  }
}
