"""The SDK preparer refuses incomplete or changed payloads before native loading."""
import importlib.util
from pathlib import Path
import tempfile
import unittest


class SdkContract(unittest.TestCase):
    def test_preparer_exists_and_refuses_an_incomplete_sdk(self):
        path = Path(__file__).with_name('sdk_ci.py')
        self.assertTrue(path.is_file(), 'no SDK CI preparer: the artifact contract is not implemented')
        spec = importlib.util.spec_from_file_location('sdk_ci', path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory() as root:
            with self.assertRaises((ValueError, FileNotFoundError)):
                module.verify(Path(root))


if __name__ == '__main__':
    unittest.main()
