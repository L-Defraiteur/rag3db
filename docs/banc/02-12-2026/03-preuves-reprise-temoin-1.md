# Preuves de reprise du témoin 1

Manifeste des fichiers conservés sur PC et tablette, hors Git ; seul ce relevé est déposé. Les sources sont les SHA poussés.

```json
{
  "red_source": "ae129bb52bb25d625f922feb4ac73597b770ed13",
  "green_source": "e961863b835df957ee5d0800661544ae85a2bfd7",
  "features": "rag3db-native,code,daemon",
  "red": {
    "tests": 1,
    "failed": 1,
    "ignored": 0,
    "filtered_out": 3440,
    "seconds": 1.98,
    "cargo_code": 101,
    "wrapper_code": 1
  },
  "green": {
    "tests": 1,
    "failed": 0,
    "ignored": 0,
    "filtered_out": 3440,
    "seconds": 7.27,
    "wrapper_code": 0,
    "restes": []
  },
  "model": "scripted_fake",
  "calls": 12,
  "token_counts": "character_estimates_not_provider_usage",
  "files": {
    "red": {
      "run.sh": {
        "bytes": 1014,
        "sha256": "f2be770ea5bfb75df0f8af86d2a5c2c97740115751efb88d2c09453fc333dbe1"
      },
      "run.log": {
        "bytes": 28186,
        "sha256": "46742b86f10a2a81ebb1b06f82546f7e74a35b0117efdaae94ac1d8dbacda48f"
      },
      "exit-code.txt": {
        "bytes": 2,
        "sha256": "4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865"
      },
      "validation/validation-oala1o2v/verdict.json": {
        "bytes": 124,
        "sha256": "efb90c4c02418781331b827aa9b6b6d6400460d5310d62f27d2d56e65becb1b9"
      }
    },
    "green": {
      "run.sh": {
        "bytes": 1014,
        "sha256": "ed35b1c0b1d7039225a2dc45c19e9e8be9e9882953acb765b55012b085041d69"
      },
      "run.log": {
        "bytes": 29011,
        "sha256": "7cf38348dad460a4222feb1445124d43774ddc98f26fe3a60e17e46e11f376bc"
      },
      "exit-code.txt": {
        "bytes": 2,
        "sha256": "9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa"
      },
      "validation/validation-ef61peg9/verdict.json": {
        "bytes": 121,
        "sha256": "970ec1875844897bdf5cc0d4f7f4ba0363e3a5eab5ba416d2281cc160893a47a"
      },
      "grid.json": {
        "bytes": 2637,
        "sha256": "fe31d0311a917ba59fa634144ef2d6dfac0ad68e3ccd8d3e7f5a6febe20464c3"
      }
    }
  }
}
```
