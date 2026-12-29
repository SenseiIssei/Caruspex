//! Tests for SAE J1939 vehicle pack primitives: broadcasts, PGN requests,
//! BAM and RTS/CTS multi-packet transport, DM11/DM3 clears, address claims,
//! 500 kbit/s bit-rate selection, and byte-exact parity with truck-j1939.json.

mod common;

use std::sync::Arc;

use caruspex_demo::{DemoAdapter, VehiclePack};
use common::{GoldenRig, assert_matches_golden, load_golden};

const TRUCK_PACK_JSON: &str = r#"{
  "format": 1,
  "id": "truck-j1939-parity",
  "name": {
    "en": "Demo truck (J1939 parity)"
  },
  "protocol": "A",
  "signals": {
    "time": {
      "builtin": "time"
    },
    "running": {
      "builtin": "truck.running"
    },
    "speed": {
      "builtin": "truck.speed"
    },
    "rpm": {
      "builtin": "truck.rpm"
    },
    "braking": {
      "builtin": "truck.braking"
    },
    "gear": {
      "builtin": "truck.gear"
    },
    "coolant": {
      "builtin": "truck.coolant"
    },
    "eng_active": {
      "j1939_dm": {
        "node": "ENGINE",
        "metric": "active"
      }
    },
    "eng_cleared": {
      "j1939_dm": {
        "node": "ENGINE",
        "metric": "cleared"
      }
    },
    "dash_offset": {
      "const": 0
    },
    "torque_moving": {
      "if": {
        "signal": "braking",
        "gt": 0.5,
        "then": 0,
        "else": 45
      }
    },
    "torque_running": {
      "if": {
        "signal": "speed",
        "lt": 1,
        "then": 8,
        "else": "torque_moving"
      }
    },
    "torque": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": "torque_running",
        "else": 0
      }
    },
    "torque_driver": {
      "math": {
        "op": "add",
        "args": [
          "torque",
          2
        ]
      }
    },
    "pedal_not_braking": {
      "if": {
        "signal": "braking",
        "gt": 0.5,
        "then": 0,
        "else": 38
      }
    },
    "pedal": {
      "if": {
        "signal": "speed",
        "gt": 1,
        "then": "pedal_not_braking",
        "else": 0
      }
    },
    "eng_load": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": {
          "math": {
            "op": "add",
            "args": [
              "pedal",
              12
            ]
          }
        },
        "else": 0
      }
    },
    "oil_temp": {
      "math": {
        "op": "sub",
        "args": [
          "coolant",
          3
        ]
      }
    },
    "fuel_deliv_p": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": 520,
        "else": 0
      }
    },
    "oil_p": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": {
          "math": {
            "op": "add",
            "args": [
              150,
              {
                "math": {
                  "op": "mul",
                  "args": [
                    "rpm",
                    0.15
                  ]
                }
              }
            ]
          }
        },
        "else": 0
      }
    },
    "coolant_p": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": 110,
        "else": 0
      }
    },
    "coolant_level": {
      "if": {
        "signal": "eng_active",
        "gt": 0.5,
        "then": 72,
        "else": 88
      }
    },
    "fuel_rate": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": {
          "math": {
            "op": "add",
            "args": [
              3,
              {
                "math": {
                  "op": "div",
                  "args": [
                    "rpm",
                    100
                  ]
                }
              }
            ]
          }
        },
        "else": 0
      }
    },
    "fuel_rate_safe": {
      "math": {
        "op": "max",
        "args": [
          "fuel_rate",
          0.1
        ]
      }
    },
    "fuel_econ": {
      "if": {
        "signal": "speed",
        "gt": 1,
        "then": {
          "math": {
            "op": "div",
            "args": [
              "speed",
              "fuel_rate_safe"
            ]
          }
        },
        "else": 0
      }
    },
    "boost": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": {
          "math": {
            "op": "div",
            "args": [
              {
                "math": {
                  "op": "sub",
                  "args": [
                    "rpm",
                    600
                  ]
                }
              },
              6
            ]
          }
        },
        "else": 0
      }
    },
    "intake_temp_raw": {
      "if": {
        "signal": "eng_active",
        "gt": 0.5,
        "then": 254,
        "else": 75
      }
    },
    "exhaust_temp": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": {
          "math": {
            "op": "add",
            "args": [
              180,
              {
                "math": {
                  "op": "div",
                  "args": [
                    "rpm",
                    5
                  ]
                }
              }
            ]
          }
        },
        "else": 15
      }
    },
    "volts": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": 27.8,
        "else": 24.8
      }
    },
    "volts_key": {
      "math": {
        "op": "sub",
        "args": [
          "volts",
          0.2
        ]
      }
    },
    "net_batt_a": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": 4,
        "else": -2
      }
    },
    "alt_a": {
      "if": {
        "signal": "running",
        "gt": 0.5,
        "then": 32,
        "else": 0
      }
    },
    "eng_hours": {
      "math": {
        "op": "add",
        "args": [
          12345.6,
          {
            "math": {
              "op": "div",
              "args": [
                "time",
                3600
              ]
            }
          }
        ]
      }
    },
    "eng_revs": {
      "math": {
        "op": "add",
        "args": [
          98765000,
          {
            "math": {
              "op": "div",
              "args": [
                {
                  "math": {
                    "op": "mul",
                    "args": [
                      "time",
                      "rpm"
                    ]
                  }
                },
                60
              ]
            }
          }
        ]
      }
    },
    "dm21_mil_km": {
      "if": {
        "signal": "eng_cleared",
        "gt": 0.5,
        "then": 0,
        "else": 37
      }
    },
    "dm21_clr_km": {
      "if": {
        "signal": "eng_cleared",
        "gt": 0.5,
        "then": 0,
        "else": 8412
      }
    },
    "dm21_mil_min": {
      "if": {
        "signal": "eng_cleared",
        "gt": 0.5,
        "then": 0,
        "else": 55
      }
    },
    "dm21_clr_min": {
      "if": {
        "signal": "eng_cleared",
        "gt": 0.5,
        "then": 0,
        "else": 9870
      }
    },
    "dist_delta": {
      "math": {
        "op": "mul",
        "args": [
          "time",
          0.012
        ]
      }
    },
    "trip_dist": {
      "math": {
        "op": "add",
        "args": [
          214.25,
          "dist_delta"
        ]
      }
    },
    "eng_odo": {
      "math": {
        "op": "add",
        "args": [
          512345.5,
          5.7,
          "dist_delta"
        ]
      }
    },
    "dash_odo": {
      "math": {
        "op": "add",
        "args": [
          512345.5,
          "dash_offset",
          "dist_delta"
        ]
      }
    },
    "tacho_odo": {
      "math": {
        "op": "add",
        "args": [
          512345.5,
          -0.6,
          "dist_delta"
        ]
      }
    },
    "trans_temp": {
      "math": {
        "op": "max",
        "args": [
          {
            "math": {
              "op": "sub",
              "args": [
                "coolant",
                10
              ]
            }
          },
          20
        ]
      }
    },
    "brake_pedal": {
      "if": {
        "signal": "braking",
        "gt": 0.5,
        "then": 30,
        "else": 0
      }
    },
    "ccvs_b0": {
      "if": {
        "signal": "speed",
        "lt": 1,
        "then": 247,
        "else": 243
      }
    }
  },
  "j1939": {
    "bitrate_kbit": 250,
    "nodes": [
      {
        "name": "ENGINE",
        "address": "00",
        "identity": "000000003E042000",
        "dm": {
          "active_lamps": "44FF",
          "inactive_lamps": "00FF",
          "active": [
            {
              "spn": 105,
              "fmi": 3,
              "count": 7
            },
            {
              "spn": 111,
              "fmi": 17,
              "count": 2
            }
          ],
          "previous": [
            {
              "spn": 1761,
              "fmi": 18,
              "count": 2
            }
          ]
        },
        "pgns": {
          "F004": {
            "fields": [
              {
                "bytes": "F0"
              },
              {
                "signal": "torque_driver",
                "bytes": 1,
                "scale": 1,
                "offset": -125
              },
              {
                "signal": "torque",
                "bytes": 1,
                "scale": 1,
                "offset": -125
              },
              {
                "signal": "rpm",
                "bytes": 2,
                "endian": "little",
                "scale": 0.125
              },
              {
                "bytes": "00FFFF"
              }
            ]
          },
          "F003": {
            "fields": [
              {
                "bytes": "FF"
              },
              {
                "signal": "pedal",
                "bytes": 1,
                "scale": 0.4
              },
              {
                "signal": "eng_load",
                "bytes": 1,
                "scale": 1
              },
              {
                "bytes": "FFFFFFFFFF"
              }
            ]
          },
          "FEEE": {
            "fields": [
              {
                "signal": "coolant",
                "bytes": 1,
                "scale": 1,
                "offset": -40
              },
              {
                "const": 28,
                "bytes": 1,
                "scale": 1,
                "offset": -40
              },
              {
                "signal": "oil_temp",
                "bytes": 2,
                "endian": "little",
                "scale": 0.03125,
                "offset": -273
              },
              {
                "bytes": "FFFFFFFF"
              }
            ]
          },
          "FEEF": {
            "fields": [
              {
                "signal": "fuel_deliv_p",
                "bytes": 1,
                "scale": 4
              },
              {
                "bytes": "FF"
              },
              {
                "const": 86,
                "bytes": 1,
                "scale": 0.4
              },
              {
                "signal": "oil_p",
                "bytes": 1,
                "scale": 4
              },
              {
                "const": 0.4,
                "bytes": 2,
                "endian": "little",
                "scale": 0.0078125,
                "offset": -250
              },
              {
                "signal": "coolant_p",
                "bytes": 1,
                "scale": 2
              },
              {
                "signal": "coolant_level",
                "bytes": 1,
                "scale": 0.4
              }
            ]
          },
          "FEF2": {
            "fields": [
              {
                "signal": "fuel_rate",
                "bytes": 2,
                "endian": "little",
                "scale": 0.05
              },
              {
                "signal": "fuel_econ",
                "bytes": 2,
                "endian": "little",
                "scale": 0.001953125
              },
              {
                "bytes": "FFFF"
              },
              {
                "const": 100,
                "bytes": 1,
                "scale": 0.4
              },
              {
                "bytes": "FF"
              }
            ]
          },
          "FEF6": {
            "fields": [
              {
                "bytes": "FF"
              },
              {
                "signal": "boost",
                "bytes": 1,
                "scale": 2
              },
              {
                "signal": "intake_temp_raw",
                "bytes": 1,
                "scale": 1
              },
              {
                "const": 100,
                "bytes": 1,
                "scale": 2
              },
              {
                "bytes": "FF"
              },
              {
                "signal": "exhaust_temp",
                "bytes": 2,
                "endian": "little",
                "scale": 0.03125,
                "offset": -273
              },
              {
                "bytes": "FF"
              }
            ]
          },
          "FEF7": {
            "fields": [
              {
                "signal": "net_batt_a",
                "bytes": 1,
                "scale": 1,
                "offset": -125
              },
              {
                "signal": "alt_a",
                "bytes": 1,
                "scale": 1
              },
              {
                "signal": "volts",
                "bytes": 2,
                "endian": "little",
                "scale": 0.05
              },
              {
                "signal": "volts",
                "bytes": 2,
                "endian": "little",
                "scale": 0.05
              },
              {
                "signal": "volts_key",
                "bytes": 2,
                "endian": "little",
                "scale": 0.05
              }
            ]
          },
          "FE56": {
            "fields": [
              {
                "const": 48,
                "bytes": 1,
                "scale": 0.4
              },
              {
                "const": 14,
                "bytes": 1,
                "scale": 1,
                "offset": -40
              },
              {
                "bytes": "FFFFFFFFFFFF"
              }
            ]
          },
          "FEE5": {
            "fields": [
              {
                "signal": "eng_hours",
                "bytes": 4,
                "endian": "little",
                "scale": 0.05
              },
              {
                "signal": "eng_revs",
                "bytes": 4,
                "endian": "little",
                "scale": 1000
              }
            ]
          },
          "FEE9": {
            "fields": [
              {
                "const": 412.5,
                "bytes": 4,
                "endian": "little",
                "scale": 0.5
              },
              {
                "const": 187654.5,
                "bytes": 4,
                "endian": "little",
                "scale": 0.5
              }
            ]
          },
          "FEDC": {
            "fields": [
              {
                "const": 9875.5,
                "bytes": 4,
                "endian": "little",
                "scale": 0.5
              },
              {
                "const": 3950.25,
                "bytes": 4,
                "endian": "little",
                "scale": 0.05
              }
            ]
          },
          "C100": {
            "fields": [
              {
                "signal": "dm21_mil_km",
                "bytes": 2,
                "endian": "little"
              },
              {
                "signal": "dm21_clr_km",
                "bytes": 2,
                "endian": "little"
              },
              {
                "signal": "dm21_mil_min",
                "bytes": 2,
                "endian": "little"
              },
              {
                "signal": "dm21_clr_min",
                "bytes": 2,
                "endian": "little"
              }
            ]
          },
          "FD7B": {
            "fields": [
              {
                "const": 82,
                "bytes": 1
              },
              {
                "const": 38,
                "bytes": 1
              },
              {
                "const": 113400,
                "bytes": 4,
                "endian": "little"
              },
              {
                "bytes": "FFFF"
              }
            ]
          },
          "FD7C": {
            "bytes": "00A0FFFFFFFFFFFF"
          },
          "FEC1": {
            "fields": [
              {
                "signal": "eng_odo",
                "bytes": 4,
                "endian": "little",
                "scale": 0.005
              },
              {
                "signal": "trip_dist",
                "bytes": 4,
                "endian": "little",
                "scale": 0.005
              }
            ]
          },
          "FEEC": {
            "fields": [
              {
                "text": "YCXTR42H4NC051739*"
              }
            ]
          },
          "FEEB": {
            "fields": [
              {
                "text": "CARUSPEX*CX-D13*E7712093*ENGINE*"
              }
            ]
          },
          "FEDA": {
            "prefix": "02",
            "fields": [
              {
                "text": "ECM 4.2.1*BOOT 1.07*"
              }
            ]
          }
        }
      },
      {
        "name": "TRANSMISSION",
        "address": "03",
        "identity": "000003003E042003",
        "pgns": {
          "F005": {
            "fields": [
              {
                "signal": "gear",
                "bytes": 1,
                "scale": 1,
                "offset": -125
              },
              {
                "const": 1,
                "bytes": 2,
                "endian": "little",
                "scale": 0.001
              },
              {
                "signal": "gear",
                "bytes": 1,
                "scale": 1,
                "offset": -125
              },
              {
                "bytes": "FFFFFFFF"
              }
            ]
          },
          "FEF8": {
            "fields": [
              {
                "bytes": "FFFFFFFF"
              },
              {
                "signal": "trans_temp",
                "bytes": 2,
                "endian": "little",
                "scale": 0.03125,
                "offset": -273
              },
              {
                "bytes": "FFFF"
              }
            ]
          },
          "FEEB": {
            "fields": [
              {
                "text": "CARUSPEX*CX-AMT12*T5520418*GEARBOX*"
              }
            ]
          },
          "FEDA": {
            "prefix": "01",
            "fields": [
              {
                "text": "TCU 2.9.0*"
              }
            ]
          }
        }
      },
      {
        "name": "BRAKES",
        "address": "0B",
        "identity": "000009003E04200B",
        "dm": {
          "active_lamps": "44FF",
          "inactive_lamps": "00FF",
          "active": [],
          "previous": [
            {
              "spn": 904,
              "fmi": 2,
              "count": 4
            }
          ]
        },
        "pgns": {
          "F001": {
            "fields": [
              {
                "bytes": "FF"
              },
              {
                "signal": "brake_pedal",
                "bytes": 1,
                "scale": 0.4
              },
              {
                "bytes": "FFFFFFFFFFFF"
              }
            ]
          },
          "FEBF": {
            "fields": [
              {
                "signal": "speed",
                "bytes": 2,
                "endian": "little",
                "scale": 0.00390625
              },
              {
                "bytes": "FFFFFFFFFFFF"
              }
            ]
          },
          "FEAE": {
            "fields": [
              {
                "const": 848,
                "bytes": 1,
                "scale": 8
              },
              {
                "bytes": "FFFFFFFFFFFFFF"
              }
            ]
          },
          "FEEB": {
            "fields": [
              {
                "text": "CARUSPEX*CX-EBS5*B3301977*BRAKES*"
              }
            ]
          },
          "FEDA": {
            "prefix": "01",
            "fields": [
              {
                "text": "EBS 5.3.2*"
              }
            ]
          }
        }
      },
      {
        "name": "CLUSTER",
        "address": "17",
        "identity": "000017003E042017",
        "pgns": {
          "FEF1": {
            "fields": [
              {
                "signal": "ccvs_b0",
                "bytes": 1
              },
              {
                "signal": "speed",
                "bytes": 2,
                "endian": "little",
                "scale": 0.00390625
              },
              {
                "bytes": "FFFFFFFFFF"
              }
            ]
          },
          "FEFC": {
            "fields": [
              {
                "bytes": "FF"
              },
              {
                "const": 62,
                "bytes": 1,
                "scale": 0.4
              },
              {
                "bytes": "FFFFFFFFFFFF"
              }
            ]
          },
          "FEE0": {
            "fields": [
              {
                "signal": "trip_dist",
                "bytes": 4,
                "endian": "little",
                "scale": 0.125
              },
              {
                "signal": "dash_odo",
                "bytes": 4,
                "endian": "little",
                "scale": 0.125
              }
            ]
          },
          "FEF5": {
            "fields": [
              {
                "const": 100.5,
                "bytes": 1,
                "scale": 0.5
              },
              {
                "const": 21,
                "bytes": 2,
                "endian": "little",
                "scale": 0.03125,
                "offset": -273
              },
              {
                "const": 12.5,
                "bytes": 2,
                "endian": "little",
                "scale": 0.03125,
                "offset": -273
              },
              {
                "const": 18,
                "bytes": 1,
                "scale": 1,
                "offset": -40
              },
              {
                "bytes": "FFFF"
              }
            ]
          },
          "FEEC": {
            "fields": [
              {
                "text": "YCXTR42H4NC051739*"
              }
            ]
          },
          "FEEB": {
            "fields": [
              {
                "text": "CARUSPEX*CX-IC2*C0091534*CLUSTER*"
              }
            ]
          },
          "FEDA": {
            "prefix": "01",
            "fields": [
              {
                "text": "IC 1.4.8*"
              }
            ]
          }
        }
      },
      {
        "name": "TACHOGRAPH",
        "address": "EE",
        "identity": "000023003E0420EE",
        "pgns": {
          "FE6C": {
            "fields": [
              {
                "bytes": "FFFFFFFFFFFF"
              },
              {
                "signal": "speed",
                "bytes": 2,
                "endian": "little",
                "scale": 0.00390625
              }
            ]
          },
          "FEC1": {
            "fields": [
              {
                "signal": "tacho_odo",
                "bytes": 4,
                "endian": "little",
                "scale": 0.005
              },
              {
                "signal": "trip_dist",
                "bytes": 4,
                "endian": "little",
                "scale": 0.005
              }
            ]
          },
          "FEEC": {
            "fields": [
              {
                "text": "YCXTR42H4NC051739*"
              }
            ]
          },
          "FEEB": {
            "fields": [
              {
                "text": "CARUSPEX*CX-DTCO4*D8812345*TACHO*"
              }
            ]
          },
          "FEDA": {
            "prefix": "01",
            "fields": [
              {
                "text": "DTCO 4.1*"
              }
            ]
          }
        }
      }
    ],
    "broadcasts": [
      {
        "node": "ENGINE",
        "pgn": "F004",
        "period_ms": 100,
        "priority": 3
      },
      {
        "node": "ENGINE",
        "pgn": "F003",
        "period_ms": 200,
        "priority": 3
      },
      {
        "node": "ENGINE",
        "pgn": "FEEE",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FEEF",
        "period_ms": 500,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FEF2",
        "period_ms": 500,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FEF6",
        "period_ms": 500,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FEF7",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FE56",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FECA",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "TRANSMISSION",
        "pgn": "F005",
        "period_ms": 200,
        "priority": 6
      },
      {
        "node": "TRANSMISSION",
        "pgn": "FEF8",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "TRANSMISSION",
        "pgn": "FECA",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "BRAKES",
        "pgn": "F001",
        "period_ms": 200,
        "priority": 6
      },
      {
        "node": "BRAKES",
        "pgn": "FEBF",
        "period_ms": 500,
        "priority": 6
      },
      {
        "node": "BRAKES",
        "pgn": "FEAE",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "BRAKES",
        "pgn": "FECA",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "CLUSTER",
        "pgn": "FEF1",
        "period_ms": 100,
        "priority": 6
      },
      {
        "node": "CLUSTER",
        "pgn": "FEFC",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "CLUSTER",
        "pgn": "FEE0",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FEC1",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "CLUSTER",
        "pgn": "FEF5",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "CLUSTER",
        "pgn": "FECA",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FD7B",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "ENGINE",
        "pgn": "FD7C",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "TACHOGRAPH",
        "pgn": "FE6C",
        "period_ms": 200,
        "priority": 3
      },
      {
        "node": "TACHOGRAPH",
        "pgn": "FEC1",
        "period_ms": 1000,
        "priority": 6
      },
      {
        "node": "TACHOGRAPH",
        "pgn": "FECA",
        "period_ms": 1000,
        "priority": 6
      }
    ]
  }
}"#;

#[test]
fn j1939_validation_rejects_unknown_broadcast_node_and_dm_node() {
    let bad_bcast = r#"{
      "format": 1,
      "id": "bad-j1939-bcast",
      "protocol": "A",
      "j1939": {
        "nodes": [{ "name": "ENGINE", "address": "00", "identity": "000000003E042000" }],
        "broadcasts": [{ "node": "GHOST", "pgn": "F004", "period_ms": 100 }]
      }
    }"#;
    assert!(VehiclePack::from_json(bad_bcast).is_err());

    let bad_dm = r#"{
      "format": 1,
      "id": "bad-j1939-dm",
      "protocol": "A",
      "signals": { "a": { "j1939_dm": { "node": "GHOST", "metric": "active" } } },
      "j1939": {
        "nodes": [{ "name": "ENGINE", "address": "00", "identity": "000000003E042000" }]
      }
    }"#;
    assert!(VehiclePack::from_json(bad_dm).is_err());
}

#[test]
fn j1939_pack_supports_500kbit_and_competing_tool_address_claim() {
    let pack_json = r#"{
      "format": 1,
      "id": "j1939-500k-tool",
      "protocol": "A",
      "j1939": {
        "bitrate_kbit": 500,
        "nodes": [{ "name": "ENGINE", "address": "00", "identity": "000000003E042000",
          "pgns": { "FEEC": { "fields": [{ "text": "TESTVIN*" }] } } }],
        "tools": [{ "address": "F9", "identity": "0081000000001234", "claim_at_ms": 230 }]
      }
    }"#;
    let pack = Arc::new(VehiclePack::from_json(pack_json).expect("valid 500k j1939 pack"));
    let mut rig = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.pack = Some(pack);
    });
    assert_eq!(rig.ask("ATE0"), "ATE0\rOK\r\r>");
    assert_eq!(rig.ask("ATL0"), "OK\r\r>");
    assert_eq!(rig.ask("ATSPA"), "OK\r\r>");
    assert_eq!(rig.ask("ATH1"), "OK\r\r>");
    assert_eq!(rig.ask("ATCAF0"), "OK\r\r>");
    // At default 250 kbit/s, 500 kbit/s pack returns CAN ERROR
    assert_eq!(rig.ask("ATCP18"), "OK\r\r>");
    assert_eq!(rig.ask("ATSHEAFFFA"), "OK\r\r>");
    assert_eq!(rig.ask("ECFE00"), "CAN ERROR\r\r>");
    // Switch to 500 kbit/s via STPBR500000 -> answers VIN and tool defends F9
    assert_eq!(rig.ask("STPBR500000"), "OK\r\r>");
    let vin_out = rig.ask_monitor("ECFE00");
    assert!(
        vin_out.contains("6 0FEEC 00 54 45 53 54 56 49 4E 2A"),
        "got: {vin_out}"
    );
    assert_eq!(rig.ask("ATSHEEFFF9"), "OK\r\r>");
    let defend = rig.ask_monitor("FFFFFFFFFFFFFFFF");
    assert!(defend.contains("34 12 00 00 00 00 81 00"), "got: {defend}");
}

#[test]
fn golden_parity_truck_j1939_all_sections() {
    let pack = Arc::new(VehiclePack::from_json(TRUCK_PACK_JSON).expect("valid truck pack"));
    let golden = load_golden("truck-j1939.json");
    let mut rig = GoldenRig::new(10.0, |o| {
        o.adapter = DemoAdapter::ObdLinkStn;
        o.pack = Some(pack);
    });
    assert_matches_golden(&mut rig, &golden, None);
}
