"""全局可替换图层配置（JSON 文件持久化 + API 读写）。"""

import json
import re
from pathlib import Path
from typing import Literal

from pydantic import BaseModel, Field, field_validator, model_validator

from app.config import LAYER_CONFIG_PATH, b_side_presets

KEY_PATTERN = re.compile(r"^[a-zA-Z0-9_-]{1,64}$")
HEX_COLOR_PATTERN = re.compile(r"^#[0-9a-fA-F]{6}$")


class ColorPreset(BaseModel):
    name: str = Field(min_length=1, max_length=64)
    color: str

    @field_validator("name")
    @classmethod
    def clean_name(cls, value: str) -> str:
        text = value.strip()
        if not text:
            raise ValueError("预设色名称不能为空")
        return text

    @field_validator("color")
    @classmethod
    def clean_color(cls, value: str) -> str:
        color = value.strip().lower()
        if not HEX_COLOR_PATTERN.fullmatch(color):
            raise ValueError(f"颜色值无效：{value!r}，应为 #RRGGBB")
        return color


class LayerSpec(BaseModel):
    key: str
    label: str = Field(min_length=1, max_length=64)
    target: str = Field(min_length=1, max_length=256)
    aliases: list[str] = Field(default_factory=list)
    kind: Literal["image", "color"]
    required: bool = False
    default_color: str | None = None
    presets: list[ColorPreset] = Field(default_factory=list)
    auto_color_from: str | None = None

    @field_validator("key")
    @classmethod
    def clean_key(cls, value: str) -> str:
        key = value.strip()
        if not KEY_PATTERN.fullmatch(key):
            raise ValueError(f"图层 key 无效：{value!r}，只能包含字母、数字、下划线或连字符（1-64 位）")
        return key

    @field_validator("label", "target")
    @classmethod
    def clean_text(cls, value: str) -> str:
        text = value.strip()
        if not text:
            raise ValueError("图层名称和目标图层名不能为空")
        return text

    @field_validator("aliases")
    @classmethod
    def clean_aliases(cls, values: list[str]) -> list[str]:
        cleaned = []
        seen = set()
        for item in values:
            text = item.strip()
            if text and text not in seen:
                seen.add(text)
                cleaned.append(text)
        return cleaned

    @field_validator("default_color")
    @classmethod
    def clean_default_color(cls, value: str | None) -> str | None:
        if value is None or not value.strip():
            return None
        color = value.strip().lower()
        if not HEX_COLOR_PATTERN.fullmatch(color):
            raise ValueError(f"默认颜色无效：{value!r}，应为 #RRGGBB")
        return color

    @field_validator("auto_color_from")
    @classmethod
    def clean_auto_source(cls, value: str | None) -> str | None:
        if value is None or not value.strip():
            return None
        return value.strip()

    @model_validator(mode="after")
    def validate_kind_fields(self):
        self.aliases = [item for item in self.aliases if item != self.target]
        if self.kind == "image":
            self.default_color = None
            self.presets = []
            self.auto_color_from = None
        else:
            if not self.default_color:
                self.default_color = self.presets[0].color if self.presets else "#ffffff"
        return self


class LayerConfig(BaseModel):
    layers: list[LayerSpec] = Field(min_length=1)

    @model_validator(mode="after")
    def validate_uniqueness_and_refs(self):
        seen_keys = set()
        seen_targets = set()
        image_keys = set()
        for layer in self.layers:
            key_norm = layer.key.casefold()
            if key_norm in seen_keys:
                raise ValueError(f"图层 key 重复：{layer.key}")
            seen_keys.add(key_norm)
            target_norm = layer.target.casefold()
            if target_norm in seen_targets:
                raise ValueError(f"目标图层名重复：{layer.target}")
            seen_targets.add(target_norm)
            if layer.kind == "image":
                image_keys.add(layer.key)
        for layer in self.layers:
            if layer.auto_color_from and layer.auto_color_from not in image_keys:
                raise ValueError(
                    f"图层「{layer.label}」的 auto_color_from={layer.auto_color_from!r} 必须指向已配置的 image 类型图层"
                )
        return self


def default_config() -> LayerConfig:
    presets = [ColorPreset(name=name, color=color) for name, color in b_side_presets()]
    default_b_color = presets[0].color if presets else "#a4b6c9"
    return LayerConfig(
        layers=[
            LayerSpec(key="a_side", label="A面", target="A面", kind="image"),
            LayerSpec(
                key="b_side",
                label="B面",
                target="B面",
                kind="color",
                default_color=default_b_color,
                presets=presets,
            ),
            LayerSpec(key="pillow", label="枕套", target="枕套", aliases=["枕头"], kind="image"),
            LayerSpec(
                key="background",
                label="背景",
                target="背景",
                kind="color",
                default_color="#eeeae3",
                auto_color_from="a_side",
            ),
        ]
    )


def load_config(path: Path | None = None) -> LayerConfig:
    target = Path(path) if path is not None else LAYER_CONFIG_PATH
    if not target.is_file():
        return default_config()
    try:
        raw = json.loads(target.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ValueError(f"无法读取图层配置文件 {target.name}：{exc}") from exc
    return LayerConfig.model_validate(raw)


def save_config(config: LayerConfig, path: Path | None = None) -> LayerConfig:
    validated = LayerConfig.model_validate(config)
    target = Path(path) if path is not None else LAYER_CONFIG_PATH
    target.parent.mkdir(parents=True, exist_ok=True)
    staged = target.with_name(target.name + ".tmp")
    staged.write_text(
        json.dumps(validated.model_dump(mode="json"), ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    staged.replace(target)
    return validated
