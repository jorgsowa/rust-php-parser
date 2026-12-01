===source===
<?php
foreach ((new A)->p as &$v) {}
foreach (f()[0] as &$v) {}
foreach ([1][0] as &$v) {}
foreach (strlen($a) as $v) {}
===ast===
{
  "stmts": [
    {
      "kind": {
        "Foreach": {
          "expr": {
            "kind": {
              "PropertyAccess": {
                "object": {
                  "kind": {
                    "Parenthesized": {
                      "kind": {
                        "New": {
                          "class": {
                            "kind": {
                              "Name": {
                                "parts": [
                                  "A"
                                ],
                                "kind": "Unqualified",
                                "span": {
                                  "start": 20,
                                  "end": 21
                                }
                              }
                            },
                            "span": {
                              "start": 20,
                              "end": 21
                            }
                          },
                          "args": []
                        }
                      },
                      "span": {
                        "start": 16,
                        "end": 21
                      }
                    }
                  },
                  "span": {
                    "start": 15,
                    "end": 22
                  }
                },
                "property": {
                  "kind": {
                    "Identifier": "p"
                  },
                  "span": {
                    "start": 24,
                    "end": 25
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
    },
    {
      "kind": {
        "Foreach": {
          "expr": {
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
                      "args": []
                    }
                  },
                  "span": {
                    "start": 46,
                    "end": 49
                  }
                },
                "index": {
                  "kind": {
                    "Int": 0
                  },
                  "span": {
                    "start": 50,
                    "end": 51
                  }
                }
              }
            },
            "span": {
              "start": 46,
              "end": 52
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 57,
              "end": 59
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 56,
            "end": 57
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 61,
              "end": 63
            }
          }
        }
      },
      "span": {
        "start": 37,
        "end": 63
      }
    },
    {
      "kind": {
        "Foreach": {
          "expr": {
            "kind": {
              "ArrayAccess": {
                "array": {
                  "kind": {
                    "Array": [
                      {
                        "key": null,
                        "kind": {
                          "Value": {
                            "kind": {
                              "Int": 1
                            },
                            "span": {
                              "start": 74,
                              "end": 75
                            }
                          }
                        },
                        "span": {
                          "start": 74,
                          "end": 75
                        }
                      }
                    ]
                  },
                  "span": {
                    "start": 73,
                    "end": 76
                  }
                },
                "index": {
                  "kind": {
                    "Int": 0
                  },
                  "span": {
                    "start": 77,
                    "end": 78
                  }
                }
              }
            },
            "span": {
              "start": 73,
              "end": 79
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 84,
              "end": 86
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 83,
            "end": 84
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 88,
              "end": 90
            }
          }
        }
      },
      "span": {
        "start": 64,
        "end": 90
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
                        "strlen"
                      ],
                      "kind": "Unqualified",
                      "span": {
                        "start": 100,
                        "end": 106
                      }
                    }
                  },
                  "span": {
                    "start": 100,
                    "end": 106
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
                          "start": 107,
                          "end": 109
                        }
                      }
                    },
                    "span": {
                      "start": 107,
                      "end": 109
                    }
                  }
                ]
              }
            },
            "span": {
              "start": 100,
              "end": 110
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 114,
              "end": 116
            }
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 118,
              "end": 120
            }
          }
        }
      },
      "span": {
        "start": 91,
        "end": 120
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 120
  }
}
