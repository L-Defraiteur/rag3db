"""The SDK preparer refuses incomplete or changed payloads before native loading."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest


class SdkContract(unittest.TestCase):
    def module(self):
        path = Path(__file__).with_name('sdk_ci.py')
        spec = importlib.util.spec_from_file_location('sdk_ci', path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def fixture(self, root, module):
        for name in module.FILES:
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(module.BUILD if name == 'BUILD_ID' else f'"{module.BUILD}"')
        data = {'schema': 1, 'build_id': module.BUILD, 'engine_source': module.SOURCE,
                'bridge_commit': 'a' * 40, 'sha256': {name: module.sha(root / name) for name in module.FILES}}
        manifest = root / 'sdk-manifest.json'
        manifest.write_text(json.dumps(data))
        return module.sha(manifest)

    def test_preparer_exists_and_refuses_an_incomplete_sdk(self):
        path = Path(__file__).with_name('sdk_ci.py')
        self.assertTrue(path.is_file(), 'no SDK CI preparer: the artifact contract is not implemented')
        spec = importlib.util.spec_from_file_location('sdk_ci', path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory() as root:
            with self.assertRaises((ValueError, FileNotFoundError)):
                module.verify(Path(root))

    def test_hashes_inventory_and_external_pin_are_checked(self):
        module = self.module()
        for damage in ('library', 'extra', 'missing', 'symlink', 'pin'):
            with self.subTest(damage=damage), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                pin = self.fixture(root, module)
                module.verify(root, pin)
                if damage == 'library':
                    (root / 'librag3db.so').write_text('changed')
                elif damage == 'extra':
                    (root / 'unexpected').write_text('foreign')
                elif damage == 'missing':
                    (root / 'libvector.rag3db_extension').unlink()
                elif damage == 'symlink':
                    (root / 'librag3db.so').unlink()
                    (root / 'librag3db.so').symlink_to('/does-not-exist')
                else:
                    pin = '0' * 64
                with self.assertRaises((ValueError, FileNotFoundError)):
                    module.verify(root, pin)

    def test_existing_preparation_is_preserved(self):
        module = self.module()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            marker = root / 'keep'
            marker.write_text('unchanged')
            with self.assertRaises(ValueError):
                module.prepare(root, root, root, 'a' * 40)
            self.assertEqual(marker.read_text(), 'unchanged')


if __name__ == '__main__':
    unittest.main()
