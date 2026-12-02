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

## Cinquième essai — sourcec9aebd6fe2

Déclaration non commitée hors du worktree de tâche ; film et vrais journaux inclus dans trace.json.

```json
{
  "banc-team-ide-20261202-c9aebd6fe2": {
    "lib-pin.txt": {
      "bytes": 115,
      "sha256": "548cfe2bc5282909a8d0e710d440f845ec95b997813b73cfd25e9341c11a5e58"
    },
    "run.sh": {
      "bytes": 1055,
      "sha256": "01a8f758cd2a2f37424340a1250bd0301091a9353bc1b520ac728b03e2b362db"
    },
    "run.log": {
      "bytes": 45275,
      "sha256": "de17ce7e41e0687cf1fe24e824c8e1e54bf87eb5d5373d7ac75c5585becc0944"
    },
    "trace.json": {
      "bytes": 12876,
      "sha256": "58fea9ffd939e9d9cf38d51353c479bcd2f6d4596dcf63da882d2f6708bbc48c"
    },
    "films/2026-12-02-221832-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-c9aebd6fe2.webm": {
      "bytes": 260936,
      "sha256": "f53af14c418bc0bc284cee1b5e074c9fc8e550dad1617918d070f7c25c2fc88b"
    },
    "films/2026-12-02-221832-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-c9aebd6fe2.json": {
      "bytes": 422,
      "sha256": "cb1a92fa2d9738117a4f5f7fc55a3c4e1f46514013853359eb4f85e746e6d227"
    },
    "validation/validation-hxqp7u0q/verdict.json": {
      "bytes": 124,
      "sha256": "0aeae4e1b6ffe60ed90129c67c92d9a558d6b87e75a9cabb45a8a9b98b2753f2"
    }
  }
}
```

## Sixième essai — source094d72380d — vert scripté

1PASS/0FAIL/0ignored/3618filtered,14.77s ; validation-sjhnyrcy VERT, verdict public ci-dessous. Film et trace incluant journaux/réponses réelles du chemin scripté copiés strictement en taille/SHA.

```json
{
  "banc-team-ide-20261202-094d72380d": {
    "lib-pin.txt": {
      "bytes": 115,
      "sha256": "548cfe2bc5282909a8d0e710d440f845ec95b997813b73cfd25e9341c11a5e58"
    },
    "run.sh": {
      "bytes": 1055,
      "sha256": "1dadb009e7f3877458a617a670d7cb1367bf75f76ccb479a1d1342e4ce1f3694"
    },
    "run.log": {
      "bytes": 63981,
      "sha256": "94fc6aad066b42b2aa916fd30165a17b66d00f6b6cab51d683588a2b28cef5de"
    },
    "trace.json": {
      "bytes": 51163,
      "sha256": "e6323e91774e55b78b88c473042bcac0c0b5efd6c08ea871be88562b1527e368"
    },
    "films/2026-12-02-222159-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-094d72380d.webm": {
      "bytes": 641522,
      "sha256": "3d552e112f9ae0ae4d1ecd5e0551ada2743edb1a3b2a6370bb58ccb7020c7b33"
    },
    "films/2026-12-02-222159-daemon_host__hive_demo_path_tests__two_agent_ide_tests__two_agents_finish_a_deli-094d72380d.json": {
      "bytes": 424,
      "sha256": "0aaa603c96468a054f25c37eea00f33057dcf860423de90fe6cafb060fca29c3"
    },
    "validation/validation-sjhnyrcy/verdict.json": {
      "bytes": 121,
      "sha256": "4d98ef2f02acafc457bc22cfa7c293aefd94c53d2eeb612305b6cf5314e1a29f"
    }
  }
}
```

### Alignement dérivé, tablette

Aligneur de la branche banc/02-12-2026-equipe-sonde-depth, commit91203956eee3e4873c2b0d08e89bab4fad437da8 ; SHA256 du script a876b96d0e488271c410db9825aa37c10f1ee43cc792e42c10f038df2abc9302. Parent : événements ToolCallStarted/Finished du journal chat. Lecture enfant : result.trace du retour réellement reçu par le parent, non événement enfant inventé ; insertion à sa délégation, provenance dans actual-calls.json. Les trois LlmCall parents sont journalisés ; deux requêtes SSE enfant et usage200/20 rendus séparément, sans prétendre une attribution de coût B2.

```json
{
  "actual-calls.json": {
    "bytes": 5995,
    "sha256": "2b8deaa31cbc45358ae05155cc7a91483936848afe124725abe7cff8cfc8acfa"
  },
  "journals.json": {
    "bytes": 37115,
    "sha256": "ae3fed90b5f2622b519bf6b3bb258cff89999691194f58eb8267e868649a679d"
  },
  "alignment.md": {
    "bytes": 1167,
    "sha256": "980dabf0d393f912ebe07b4e0e943908e71e8f875b8414fc7d6c4c8a2e51e36b"
  }
}
```

Écart(c) accepté : découverte list_files facultative omise, le fichier source est nommé dans la consigne déléguée. Les quatre outils nécessaires correspondent ; aucun appel supplémentaire ni échoué. Les jetons parents MockLlm sont estimés, ceux de l’enfant déclarés par le faux SSE ; ce ne sont pas des jetons facturés.
