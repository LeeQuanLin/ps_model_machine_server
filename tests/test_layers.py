import asyncio
import json
import tempfile
import unittest
from contextlib import ExitStack
from io import BytesIO
from pathlib import Path
from unittest.mock import patch
from uuid import uuid4

from fastapi import HTTPException, UploadFile
from PIL import Image
from pydantic import ValidationError

from app import layers, main, products, store, worker


def png_upload(name="art.png"):
    buffer = BytesIO()
    Image.new("RGB", (8, 8), "#112233").save(buffer, "PNG")
    buffer.seek(0)
    return UploadFile(buffer, filename=name)


class LayerConfigTest(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        root = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        self.data = root / "studio"
        self.layer_file = root / "templates" / "layers.json"
        self.layer_file.parent.mkdir()
        for module in (main, store, worker):
            stack.enter_context(patch.object(module, "DATA", self.data))
        stack.enter_context(patch.object(layers, "LAYER_CONFIG_PATH", self.layer_file))
        self.psd = self.layer_file.parent / "样机.psd"
        self.psd.write_bytes(b"test psd")
        stack.enter_context(patch.object(products, "TEMPLATES", self.layer_file.parent))
        stack.enter_context(patch.object(main, "templates", return_value={self.psd.name: self.psd}))
        stack.enter_context(patch.object(main, "detail_template", return_value=None))
        stack.enter_context(patch.object(worker, "template_files", return_value={self.psd.name: self.psd}))
        store.initialize()

    def test_health_and_config_endpoints(self):
        status = main.health()
        self.assertEqual(status["status"], "ok")
        self.assertEqual(status["version"], main.app.version)

        cfg = main.get_config()
        self.assertEqual(cfg["templates"], ["样机.psd"])
        self.assertEqual([item["key"] for item in cfg["layers"]], ["a_side", "b_side", "pillow", "background"])
        self.assertEqual(cfg["max_upload_bytes"], main.LIMIT)

    def test_web_ui_routes_are_removed(self):
        paths = {route.path for route in main.app.routes}
        self.assertNotIn("/", paths)
        self.assertNotIn("/static", paths)

    def test_save_and_reload_layers_json(self):
        custom = layers.LayerConfig(
            layers=[
                layers.LayerSpec(key="front", label="正面图案", target="贴图区/正面", aliases=["主图"], kind="image", required=True),
                layers.LayerSpec(
                    key="tint",
                    label="底色",
                    target="底色层",
                    kind="color",
                    required=True,
                    default_color="#AABBCC",
                    presets=[layers.ColorPreset(name="浅灰", color="#AABBCC")],
                    auto_color_from="front",
                ),
            ]
        )
        saved = main.update_layers(custom)
        self.assertTrue(self.layer_file.is_file())
        self.assertEqual(saved["layers"][1]["default_color"], "#aabbcc")

        reloaded = main.get_layers()
        self.assertEqual(reloaded, saved)
        disk_json = json.loads(self.layer_file.read_text(encoding="utf-8"))
        self.assertEqual(disk_json["layers"][0]["aliases"], ["主图"])

    def test_layer_config_rejects_invalid_definitions(self):
        with self.assertRaises(ValidationError):
            layers.LayerConfig(
                layers=[
                    layers.LayerSpec(key="dup", label="图层1", target="A", kind="image"),
                    layers.LayerSpec(key="dup", label="图层2", target="B", kind="image"),
                ]
            )
        with self.assertRaises(ValidationError):
            layers.LayerConfig(
                layers=[
                    layers.LayerSpec(key="k1", label="图层1", target="同名", kind="image"),
                    layers.LayerSpec(key="k2", label="图层2", target="同名", kind="color"),
                ]
            )
        with self.assertRaises(ValidationError):
            layers.LayerConfig(
                layers=[
                    layers.LayerSpec(key="bg", label="背景", target="背景", kind="color", auto_color_from="missing"),
                ]
            )

    def test_custom_layers_flow_through_sku_and_worker(self):
        main.update_layers(
            layers.LayerConfig(
                layers=[
                    layers.LayerSpec(
                        key="front_art",
                        label="正面花型",
                        target="贴图区/正面",
                        aliases=["正面备用"],
                        kind="image",
                        required=True,
                    ),
                    layers.LayerSpec(
                        key="back_color",
                        label="背面颜色",
                        target="背面",
                        kind="color",
                        required=True,
                        default_color="#a4b6c9",
                    ),
                ]
            )
        )
        product_id = uuid4()
        main.create_product(product_id, main.ProductForm(name="自定义产品"))

        # Missing required image should fail with 422
        with self.assertRaises(HTTPException) as missing_exc:
            main.submit_sku_layers(product_id, uuid4(), "缺图SKU", self.psd.name, {"back_color": "#123456"}, {})
        self.assertEqual(missing_exc.exception.status_code, 422)

        # Unknown key should fail with 422
        with self.assertRaises(HTTPException) as unknown_exc:
            main.submit_sku_layers(
                product_id,
                uuid4(),
                "未知键SKU",
                self.psd.name,
                {"back_color": "#123456", "unknown": "#000000"},
                {"front_art": png_upload()},
            )
        self.assertEqual(unknown_exc.exception.status_code, 422)

        # Valid submission runs through worker with target/colors/aliases preserved
        sku_id = uuid4()
        main.submit_sku_layers(
            product_id,
            sku_id,
            "自定义SKU",
            self.psd.name,
            {"back_color": "#123456"},
            {"front_art": png_upload()},
        )

        captured = {}

        def fake_render(template, output, pairs, *, colors=None, aliases=None, **kwargs):
            captured["pairs"] = [name for name, _ in pairs]
            captured["colors"] = colors
            captured["aliases"] = aliases
            Image.new("RGB", (40, 40)).save(output)
            return []

        with patch.object(worker, "render", side_effect=fake_render):
            worker.generate.run(sku_id.hex)

        self.assertEqual(captured["pairs"], ["贴图区/正面", "背面"])
        self.assertEqual(captured["colors"], {"背面": "#123456"})
        self.assertEqual(captured["aliases"], {"贴图区/正面": ["正面备用"]})

    def test_dynamic_multipart_endpoint_parsing(self):
        main.update_layers(
            layers.LayerConfig(
                layers=[
                    layers.LayerSpec(key="logo", label="Logo", target="Logo层", kind="image", required=True),
                    layers.LayerSpec(key="base", label="底色", target="底色层", kind="color", required=True),
                ]
            )
        )
        product_id = uuid4()
        sku_id = uuid4()
        main.create_product(product_id, main.ProductForm(name="Multipart测试"))

        class FakeForm:
            def __init__(self, items):
                self._items = items

            def get(self, key, default=None):
                for k, v in self._items:
                    if k == key:
                        return v
                return default

            def __contains__(self, key):
                return any(k == key for k, _ in self._items)

            def __getitem__(self, key):
                for k, v in self._items:
                    if k == key:
                        return v
                raise KeyError(key)

            def multi_items(self):
                return list(self._items)

        class FakeRequest:
            async def form(self):
                return FakeForm([
                    ("sku_name", "S1"),
                    ("template", "样机.psd"),
                    ("colors", json.dumps({"base": "#abcdef"})),
                    ("file:logo", png_upload("logo.png")),
                ])

        result = asyncio.run(main.submit_sku(product_id, sku_id, FakeRequest()))
        self.assertEqual(result["sku_count"], 1)
        self.assertEqual(result["skus"][0]["name"], "S1")


if __name__ == "__main__":
    unittest.main()
