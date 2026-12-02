# Preuves des premiers essais IDE à deux agents

Source7c1e8c13e3cbd36ffc7c3cfdb599e1bfaceb9652. Deux rouges distincts, pas de coopération qualifiée ni Vertex. Copies exclusives tablette/PC ; autorite.json exclu. Le champ raw actual_model_calls=false désigne ici les modèles réels/payants : les appels de l’orchestrateur scripté ont réellement joué au second essai, l’analyste a reçu zéro requête.

```json
{
  "banc-team-ide-20261202-7c1e8c13e3": {
    "run.sh": {
      "bytes": 997,
      "sha256": "2f301a31e19b207ace968ec6bd5ebdfd3eb8434c5446d69cd6b029a27c73602f"
    },
    "run.log": {
      "bytes": 23831,
      "sha256": "9fca4ad2219f6d8b2b4690eb12b2428e3fe32fc1bbf0f70dbd716de094d4989c"
    },
    "lib-pin.txt": {
      "bytes": 115,
      "sha256": "548cfe2bc5282909a8d0e710d440f845ec95b997813b73cfd25e9341c11a5e58"
    },
    "exit-code.txt": {
      "bytes": 2,
      "sha256": "4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865"
    },
    "validation/validation-e5ronz76/verdict.json": {
      "bytes": 124,
      "sha256": "8665aba1e1485017c54161100aef745c64148a8708f2979b32f540d854e81d56"
    }
  },
  "banc-team-ide-20261202-7c1e8c13e3-token-count": {
    "run.sh": {
      "bytes": 1067,
      "sha256": "d844b6600b0c44fe459535d247d5f1de420d398d647a0f3a28404f2b86465487"
    },
    "run.log": {
      "bytes": 29015,
      "sha256": "2f03a7121b0ed39c3737ae77186f37768d736806283d81dac6c1429fe6205278"
    },
    "lib-pin.txt": {
      "bytes": 115,
      "sha256": "548cfe2bc5282909a8d0e710d440f845ec95b997813b73cfd25e9341c11a5e58"
    },
    "exit-code.txt": {
      "bytes": 2,
      "sha256": "4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865"
    },
    "validation/validation-fh6sb8v9/verdict.json": {
      "bytes": 124,
      "sha256": "38f42aa271fde64b0c876f383110992cc526723a9cfeeac37812a47ca916c8ab"
    },
    "trace.json": {
      "bytes": 1274,
      "sha256": "755fa94c1c9e679c117b9c3a722c0011bb331636d9141bba2925fb459b5b5c22"
    },
    "films/2026-12-02-220700-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-7c1e8c13e3.webm": {
      "bytes": 293533,
      "sha256": "0834b86ee80bbf19e276b955654668814aa3cb5f25065dc941c397d03e54fbc5"
    },
    "films/2026-12-02-220700-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-7c1e8c13e3.json": {
      "bytes": 422,
      "sha256": "132a6ef0e3cf92f4e83cd9e6bd38f635338f2774c8dd901df5670e0fdbf09d90"
    }
  }
}
```

## Troisième essai — source7f33c7e0de

Archive identique PC/tablette, hors fichiers d’autorité.

```json
{
  "banc-team-ide-20261202-7f33c7e0de": {
    "lib-pin.txt": {
      "bytes": 115,
      "sha256": "548cfe2bc5282909a8d0e710d440f845ec95b997813b73cfd25e9341c11a5e58"
    },
    "run.sh": {
      "bytes": 1055,
      "sha256": "21c938471c979ee81672333f40c3ede96485e625095fc81ce1f8bc9d6fdd6b39"
    },
    "run.log": {
      "bytes": 21304,
      "sha256": "3c658bcbe3f9a5b45702c0aec9e4a8bc36bcbaff2726a374edb0e9f4654a2e71"
    },
    "exit-code.txt": {
      "bytes": 2,
      "sha256": "4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865"
    },
    "validation/validation-liscgypi/verdict.json": {
      "bytes": 124,
      "sha256": "ecc5193a5354f729d556f738342a8a899d803c888baf19e749ef9b347c41cb53"
    }
  }
}
```

## Quatrième essai — sourcefcf1bebd7f

Refus de copie pendant indexation ; film préservé. Le premier lancement de superviseur avait refusé un chemin de script erroné, sans exécuter Cargo ; son diagnostic séparé est conservé.

```json
{
  "banc-team-ide-20261202-fcf1bebd7f": {
    "lib-pin.txt": {
      "bytes": 115,
      "sha256": "548cfe2bc5282909a8d0e710d440f845ec95b997813b73cfd25e9341c11a5e58"
    },
    "run.sh": {
      "bytes": 1055,
      "sha256": "0561c7089f1b48063445c0c5f721484f39ea2607d2258144b9abea861e0933d3"
    },
    "launcher-path-refusal.log": {
      "bytes": 162,
      "sha256": "9d7ac77a257eb75f63e349a73a1ade7918e40d6197385e51a38327695a2b1034"
    },
    "run.log": {
      "bytes": 29189,
      "sha256": "60a244c95ef20777b91a73ddbb858eff493e28c4fa074a6fad9124e2aaec03d2"
    },
    "films/2026-12-02-221650-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-fcf1bebd7f.webm": {
      "bytes": 199088,
      "sha256": "f83af589d47a1b91b92b8877f4284394f6030b66353a3d628150175ffbf24e3c"
    },
    "films/2026-12-02-221650-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-fcf1bebd7f.json": {
      "bytes": 422,
      "sha256": "ffd13d5437cf81f38ba5b254343a3f51a328b9b2e8e092ce0fb68e20812a76ca"
    },
    "validation/validation-wegzt6m_/verdict.json": {
      "bytes": 124,
      "sha256": "a4854120e74ab96d398e2817601f87ea9355c31947b14092bb0a186b6f0f3720"
    }
  }
}
```
