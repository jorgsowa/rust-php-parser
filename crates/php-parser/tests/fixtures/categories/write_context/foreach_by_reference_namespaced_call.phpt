===source===
<?php
namespace N;
foreach (str_contains($a, $b) as &$v) {}
foreach (strlen($a) as &$v) {}
===ast===
{
  "stmts": [
    {
      "kind": {
        "Namespace": {
          "name": {
            "parts": [
              "N"
            ],
            "kind": "Unqualified",
            "span": {
              "start": 16,
              "end": 17
            }
          },
          "body": "Simple"
        }
      },
      "span": {
        "start": 6,
        "end": 18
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
                        "str_contains"
                      ],
                      "kind": "Unqualified",
                      "span": {
                        "start": 28,
                        "end": 40
                      }
                    }
                  },
                  "span": {
                    "start": 28,
                    "end": 40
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
                          "start": 41,
                          "end": 43
                        }
                      }
                    },
                    "span": {
                      "start": 41,
                      "end": 43
                    }
                  },
                  {
                    "name": null,
                    "kind": {
                      "Value": {
                        "kind": {
                          "Variable": "b"
                        },
                        "span": {
                          "start": 45,
                          "end": 47
                        }
                      }
                    },
                    "span": {
                      "start": 45,
                      "end": 47
                    }
                  }
                ]
              }
            },
            "span": {
              "start": 28,
              "end": 48
            }
          },
          "key": null,
          "value": {
            "kind": {
              "Variable": "v"
            },
            "span": {
              "start": 53,
              "end": 55
            }
          },
          "by_ref": true,
          "by_ref_span": {
            "start": 52,
            "end": 53
          },
          "body": {
            "kind": {
              "Block": []
            },
            "span": {
              "start": 57,
              "end": 59
            }
          }
        }
      },
      "span": {
        "start": 19,
        "end": 59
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
                        "start": 69,
                        "end": 75
                      }
                    }
                  },
                  "span": {
                    "start": 69,
                    "end": 75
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
                          "start": 76,
                          "end": 78
                        }
                      }
                    },
                    "span": {
                      "start": 76,
                      "end": 78
                    }
                  }
                ]
              }
            },
            "span": {
              "start": 69,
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
        "start": 60,
        "end": 90
      }
    }
  ],
  "span": {
    "start": 0,
    "end": 90
  }
}
