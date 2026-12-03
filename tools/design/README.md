# Designs de la Ruche

Pour valider le dossier créé par un agent, puis produire le fichier à transmettre à un collègue, depuis la racine du dépôt avec Python 3.9+ et Node installé :

```sh
python3 tools/design/reader.py validate docs/maquettes/ruche
python3 tools/design/reader.py render docs/maquettes/ruche -o /tmp/ruche.html
```

Ouvre le HTML dans un navigateur. Le menu suit l’ordre des écrans et « Canvas » montre leur disposition. Les interactions s’exécutent localement. Un collègue peut ouvrir le même fichier hors ligne. L’export contient les données d’exemple et le code des planches.

Un dossier regroupe un `canvas.json` de version 3 et les planches `*.dc.html` déclarées dans `boards`. Chaque planche a une position `x, y`, une taille positive `w, h` et éventuellement un `title`. Le tableau `order` énumère chaque nom une fois. Le gabarit `x-dc` admet le HTML, le SVG, les styles, les liaisons `{{nom.champ}}`, les boucles `sc-for list="{{items}}" as="item"` et les conditions `sc-if value="{{visible}}"`. Son script `text/x-dc` déclare une classe `Component extends DCLogic`. La méthode `renderVals()` fournit les valeurs et gestionnaires. Les valeurs par défaut de `data-props` alimentent `this.props`.

La validation vérifie le manifeste, les noms de fichier, les balises imbriquées, les directives et la syntaxe JavaScript (code de sortie 1 en cas d’erreur). La prévisualisation exécute ensuite le composant dans une iframe isolée. Envoyer un design revient à partager du code actif ; les données doivent être partageables. Les fichiers d’images et de polices reconnus dans `_blob/` sont inclus. Un fichier absent déclenche un avertissement, les polices de remplacement du navigateur prennent le relais. Les URL de polices distantes ne sont pas chargées.

Le moteur de rendu livré avec l’export est Preact 10.29.2, distribution UMD de `preact@10.29.2`, sous licence MIT (voir `vendor/LICENSE.preact`). Aucune installation npm chez le destinataire.

### Écrire une planche en JSX

Pour une nouvelle planche, le composant peut porter directement son rendu. Le champ `title` du canvas nomme la planche dans le lecteur. Exemple de fichier `Counter.dc.html` :

```html
<script type="text/jsx" data-dc-script>
class Component extends DCLogic {
  state = {count: 0};
  render() {
    return <button onClick={() => this.setState({count: this.state.count + 1})}>
      Votes · {this.state.count}
    </button>;
  }
}
</script>
```

Le validateur et l’exporteur utilisent l’esbuild de l’IDE (ou la commande `esbuild` du PATH) pour transformer le JSX en appels Preact. Le composant et ses données sont autonomes, sans import de module distant. Le destinataire reçoit uniquement le HTML compilé.
