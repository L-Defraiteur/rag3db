#!/usr/bin/env python3
"""Fournisseur CPU explicitement factice, sans gestionnaire de résidence.

Ticket docs/embarquement/tickets/2026-11-12-gerer-activation-et-residence-des-modeles.md.
Les gates bloquent la construction/chauffe avant écoute. Le journal est la vérité
terrain du processus ; l'appelant réel doit fournir ses propres états et annulations.
Aucun téléchargement, import ML ni accès GPU.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def arguments():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--adresse', default='127.0.0.1:0')
    p.add_argument('--modele', default='fixture-residence-384')
    p.add_argument('--dim', type=int, default=384)
    p.add_argument('--generation', required=True)
    p.add_argument('--journal', type=Path, required=True)
    p.add_argument('--liberer-chargement', type=Path)
    p.add_argument('--liberer-chauffe', type=Path)
    p.add_argument('--budget-pret-ms', type=int, default=10000)
    p.add_argument('--echec-chauffe')
    # Le groupe, comme rag3weaver-embeddings : le creux sur le modèle servi, le
    # relecteur et l'OCR par les variables du service réel.
    p.add_argument('--sparse', action='store_true')
    # Le dual (dense et creux en un passage), comme bge-m3 au service réel.
    p.add_argument('--dual', action='store_true')
    # Un fournisseur lent (le débit sous le seuil d'un repli) : chaque /embed attend.
    p.add_argument('--lent-ms', type=int, default=0)
    # Le service réel quand un calcul panique (lot du 503, 15 novembre 2026) : le premier /embed rend
    # un 503 nommé, écrit la ligne d'arrêt, puis sort avec le code 70 ; un redémarrage qui trouve le
    # marqueur sort aussitôt, comme une carte qui reste refusée.
    p.add_argument('--arret-nomme', type=Path)
    a = p.parse_args()
    if a.dim <= 0 or a.budget_pret_ms <= 0:
        p.error('dimension et budget strictement positifs exigés')
    if not a.adresse.startswith('127.0.0.1:'):
        p.error('fixture privée sur 127.0.0.1 uniquement')
    if a.arret_nomme is not None and a.arret_nomme.exists():
        print('✗ arrêt : la carte refuse toujours la réservation (code 70)', file=sys.stderr, flush=True)
        sys.exit(70)
    return a


class Fixture(ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, args):
        self.args = args
        self.lock = threading.Lock()
        self.deadline = time.monotonic() + args.budget_pret_ms / 1000
        # En ajout : un fournisseur relancé (activation à la demande, après une
        # éviction) écrit à la suite du précédent ; chaque démarrage y laisse
        # son `constructeur_demarre`, que les témoins comptent.
        self.log = args.journal.open('a', encoding='utf-8')
        self.stopped = False
        self.stop_requested = False
        # Les baux d'usage et l'éviction, comme le service réel
        # (src/daemon/embeddings.rs) : numéro -> échéance, calculs en cours,
        # dernière activité, délai d'éviction déclaré par l'activation.
        self.baux = {}
        self.prochain_bail = 0
        self.en_cours = 0
        self.derniere = time.monotonic()
        delai = os.environ.get('RAG3WEAVER_EVICTION_INACTIVITE_S')
        self.eviction = int(delai) if delai and delai.isdigit() else None
        super().__init__(('127.0.0.1', int(args.adresse.rsplit(':', 1)[1])), Handler, bind_and_activate=False)

    def event(self, event, **values):
        with self.lock:
            self.log.write(json.dumps(dict(event=event, monotonic_ns=time.monotonic_ns(), pid=os.getpid(),
                                           generation=self.args.generation, modele=self.args.modele,
                                           dim=self.args.dim, factice=True, **values)) + '\n')
            self.log.flush()

    def gate(self, path, phase):
        self.service_actions()
        self.event(phase + '_attente')
        while path is not None and not path.is_file():
            self.service_actions()
            if time.monotonic() >= self.deadline:
                self.event('erreur', phase=phase, cause='budget de préparation dépassé')
                raise TimeoutError(phase)
            time.sleep(.01)
        self.service_actions()
        if time.monotonic() >= self.deadline:
            raise TimeoutError(phase)
        self.event(phase + '_termine')

    def baux_actifs(self):
        maintenant = time.monotonic()
        with self.lock:
            self.baux = {n: e for n, e in self.baux.items() if e > maintenant}
            return len(self.baux)

    def inactif_depuis(self):
        if self.baux_actifs() or self.en_cours:
            return None
        return time.monotonic() - self.derniere

    def guetter(self):
        """Sans bail ni calcul pendant le délai déclaré : le dire et s'arrêter."""
        while self.eviction is not None and not self.stopped:
            time.sleep(.2)
            inactif = self.inactif_depuis()
            if inactif is not None and inactif >= self.eviction:
                self.event('evince', raison=f'aucun bail ni calcul depuis {int(inactif)} s (délai déclaré {self.eviction} s)')
                threading.Thread(target=self.shutdown, daemon=True).start()
                return

    def identity(self):
        # Contrat santé existant, sans inventer le schéma futur de chauffe.
        identity = dict(service='rag3weaver-embeddings', modele=self.args.modele, dim=self.args.dim,
                    dual=False, sparse=False, factice=True, precision='f32-fixture',
                    executable=str(Path(__file__).resolve()), lot_conseille=[8, 64])
        # Déclaration reçue du gestionnaire, pas preuve de placement physique.
        keys = {'profil': 'RAG3WEAVER_ACTIVATION_PROFIL',
                'peripherique': 'RAG3WEAVER_ACTIVATION_PERIPHERIQUE',
                'recette': 'RAG3WEAVER_ACTIVATION_IDENTITE'}
        declared = {field: os.environ.get(key) for field, key in keys.items()}
        if all(value is not None for value in declared.values()):
            identity['activation'] = declared
        identity['usage'] = {'baux': self.baux_actifs(), 'en_cours': self.en_cours}
        identity['sparse'] = bool(self.args.sparse)
        identity['dual'] = bool(self.args.dual)
        for cle, variable in (('reranker', 'RAG3WEAVER_RERANK_MODEL'), ('ocr', 'RAG3WEAVER_OCR_MODEL')):
            valeur = (os.environ.get(variable) or '').strip()
            if valeur:
                identity[cle] = valeur
        # Les relances après plantage que l'activation lui a dites (src/daemon/embeddings.rs).
        relances = os.environ.get('RAG3WEAVER_ACTIVATION_RELANCES')
        if relances is not None and relances.strip().isdigit():
            identity['relances'] = int(relances)
        if self.eviction is not None:
            inactif = self.inactif_depuis()
            identity['eviction'] = {'inactivite_s': self.eviction, 'inactif_depuis_ms': int((inactif or 0) * 1000)}
        return identity

    def service_actions(self):
        # Le signal ne lève rien au milieu d'un verrou de Thread.start :
        # socketserver pourrait absorber l'exception qui masque SystemExit.
        # Ce point est hors du traitement d'une requête ; finally ferme la fixture.
        if self.stop_requested:
            raise SystemExit(0)

    def close(self):
        if not self.stopped:
            self.stopped = True
            self.server_close()
            self.event('arrete')
            self.log.close()


class Handler(BaseHTTPRequestHandler):
    server_version = 'FixtureResidenceCPU/1'

    def log_message(self, *_):
        pass

    def answer(self, status, value):
        data = json.dumps(value, separators=(',', ':')).encode()
        self.send_response(status)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(data)))
        # HTTP/1.0 ferme après chaque réponse : le dire, pour qu'aucun client
        # ne garde la connexion pour la requête suivante.
        self.send_header('Connection', 'close')
        self.end_headers()
        self.wfile.write(data)

    def drain(self):
        """Lire le corps d'une requête qu'on refuse : fermer une connexion
        avec des octets non lus envoie un reset, que le client peut lire comme
        « Peer disconnected » sur sa requête suivante (une fois sur vingt,
        13 novembre 2026, depuis que l'activation pose un bail : POST /bail,
        route que ce fournisseur ne sert pas)."""
        try:
            size = int(self.headers.get('Content-Length', '0'))
        except ValueError:
            size = 0
        if 0 < size <= 65536:
            self.rfile.read(size)

    def do_GET(self):
        if self.path != '/sante':
            return self.answer(404, {'error': 'route absente'})
        self.server.event('sante_servie')
        self.answer(200, self.server.identity())

    def corps_json(self):
        try:
            size = int(self.headers.get('Content-Length', '0'))
        except ValueError:
            size = 0
        if not 0 < size <= 65536:
            return {}
        try:
            return json.loads(self.rfile.read(size))
        except (ValueError, UnicodeError):
            return {}

    def do_POST(self):
        self.server.derniere = time.monotonic()
        if self.path in ('/bail', '/bail/renouveler', '/bail/rendre'):
            corps = self.corps_json()
            duree = max(1, min(3600, int(corps.get('duree_s') or 60)))
            with self.server.lock:
                if self.path == '/bail':
                    self.server.prochain_bail += 1
                    numero = self.server.prochain_bail
                    self.server.baux[numero] = time.monotonic() + duree
                    reponse = (200, {'bail': numero, 'duree_s': duree})
                elif self.path == '/bail/renouveler':
                    numero = corps.get('bail')
                    if numero in self.server.baux and self.server.baux[numero] > time.monotonic():
                        self.server.baux[numero] = time.monotonic() + duree
                        reponse = (200, {'bail': numero, 'duree_s': duree})
                    else:
                        reponse = (404, {'error': f'bail {numero} inconnu, rendu ou expiré'})
                else:
                    numero = corps.get('bail')
                    reponse = (200, {'bail': numero, 'rendu': self.server.baux.pop(numero, None) is not None})
            self.server.derniere = time.monotonic()
            return self.answer(*reponse)
        if self.path in ('/embed_sparse', '/embed_dual', '/rerank', '/ocr'):
            return self.groupe()
        if self.path != '/embed':
            self.drain()
            return self.answer(404, {'error': 'route absente'})
        try:
            size = int(self.headers.get('Content-Length', '-1'))
            if not 0 < size <= 65536:
                return self.answer(400, {'error': 'corps absent ou trop grand'})
            request = json.loads(self.rfile.read(size))
            texts = request.get('texts') if isinstance(request, dict) else None
            if not isinstance(texts, list) or not texts or len(texts) > 8 or any(not isinstance(x, str) for x in texts):
                return self.answer(400, {'error': 'texts doit être une liste non vide de 1 à 8 chaînes'})
        except (ValueError, UnicodeError):
            return self.answer(400, {'error': 'JSON invalide'})
        self.server.event('embed_commence', textes=len(texts))
        if self.server.args.arret_nomme is not None:
            self.server.args.arret_nomme.write_text('mort')
            self.answer(503, {'error': 'calcul en panique sur la carte : failed to reserve 4102146304 bytes'})
            print('✗ arrêt : le calcul a paniqué (failed to reserve 4102146304 bytes) : serveur de la carte empoisonné (code 70)', file=sys.stderr, flush=True)
            threading.Timer(0.2, lambda: os._exit(70)).start()
            return
        self.server.en_cours += 1
        if self.server.args.lent_ms > 0:
            time.sleep(self.server.args.lent_ms / 1000)
        vectors = []
        for text in texts:
            h = hashlib.sha256(text.encode()).digest()
            vectors.append([(h[i % len(h)] - 127.5) / 127.5 for i in range(self.server.args.dim)])
        self.server.en_cours -= 1
        self.server.derniere = time.monotonic()
        self.answer(200, {'vectors': vectors})
        self.server.event('embed_termine', textes=len(texts))


def _groupe(self):
    """Le creux, le relecteur et l'OCR du groupe : déterministes, sur CPU, aux
    formes de src/daemon/embeddings.rs (repondre_a)."""
    corps = self.corps_json()
    route = self.path.strip('/')
    if route == 'embed_sparse' and not self.server.args.sparse:
        return self.answer(404, {'error': 'pas de creux'})
    if route == 'embed_dual' and not self.server.args.dual:
        return self.answer(404, {'error': 'pas de dual'})
    if route == 'rerank' and not (os.environ.get('RAG3WEAVER_RERANK_MODEL') or '').strip():
        return self.answer(404, {'error': 'pas de relecteur'})
    if route == 'ocr' and not (os.environ.get('RAG3WEAVER_OCR_MODEL') or '').strip():
        return self.answer(404, {'error': 'pas d OCR'})
    self.server.event(route + '_commence')
    self.server.en_cours += 1
    try:
        if route == 'embed_dual':
            textes = corps.get('texts') or []
            dense, creux = [], []
            for texte in textes:
                h = hashlib.sha256(texte.encode()).digest()
                dense.append([(h[i % len(h)] - 127.5) / 127.5 for i in range(self.server.args.dim)])
                indices = sorted({int.from_bytes(h[i:i + 2], 'big') % 1000 for i in range(0, 8, 2)})
                creux.append({'indices': indices, 'values': [1.0] * len(indices)})
            reponse = {'dense': dense, 'sparse': creux}
        elif route == 'embed_sparse':
            textes = corps.get('texts') or []
            creux = []
            for texte in textes:
                h = hashlib.sha256(texte.encode()).digest()
                indices = sorted({int.from_bytes(h[i:i + 2], 'big') % 1000 for i in range(0, 8, 2)})
                creux.append({'indices': indices, 'values': [1.0] * len(indices)})
            reponse = {'sparse': creux}
            if corps.get('spans'):
                reponse['spans'] = [[[0, len(t.encode()), 1.0]] for t in textes]
        elif route == 'rerank':
            mots = set(str(corps.get('query', '')).lower().split())
            reponse = {'scores': [float(len(mots & set(str(p).lower().split()))) for p in corps.get('passages') or []]}
        else:
            import base64
            w, h = int(corps.get('width', 0)), int(corps.get('height', 0))
            try:
                rgb = base64.b64decode(corps.get('rgb', ''), validate=True)
            except ValueError:
                return self.answer(400, {'error': 'image illisible'})
            if w <= 0 or h <= 0 or len(rgb) != w * h * 3:
                return self.answer(400, {'error': 'image de taille fausse'})
            reponse = {'width': w, 'height': h, 'lines': [{'text': 'fixture', 'confidence': 1.0,
                       'quad': [[0.0, 0.0], [float(w), 0.0], [float(w), float(h)], [0.0, float(h)]]}]}
    finally:
        self.server.en_cours -= 1
        self.server.derniere = time.monotonic()
    self.answer(200, reponse)
    self.server.event(route + '_termine')


Handler.groupe = _groupe


def main():
    args = arguments()
    fixture = Fixture(args)
    def stop(_sig, _frame):
        fixture.stop_requested = True
    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)
    try:
        fixture.event('constructeur_demarre')
        fixture.gate(args.liberer_chargement, 'chargement')
        fixture.event('chauffe_commence')
        fixture.gate(args.liberer_chauffe, 'chauffe')
        if args.echec_chauffe:
            fixture.event('erreur', phase='chauffe', cause=args.echec_chauffe)
            return 3
        fixture.server_bind()
        fixture.server_activate()
        fixture.event('pret', adresse=f'127.0.0.1:{fixture.server_address[1]}')
        fixture.derniere = time.monotonic()
        threading.Thread(target=fixture.guetter, daemon=True).start()
        print('adresse liée : 127.0.0.1:' + str(fixture.server_address[1]), flush=True)
        fixture.serve_forever(poll_interval=.02)
        return 0
    except TimeoutError:
        return 4
    finally:
        fixture.close()


if __name__ == '__main__':
    sys.exit(main())
