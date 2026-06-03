import pytest
from unittest.mock import patch
from PIL import Image


def test_extract_coords_from_text_basic():
    from ocr import extract_coords_from_text
    assert extract_coords_from_text("94, 31") == (94, 31)


def test_extract_coords_chinese_comma():
    from ocr import extract_coords_from_text
    assert extract_coords_from_text("94，31") == (94, 31)


def test_extract_coords_no_space():
    from ocr import extract_coords_from_text
    assert extract_coords_from_text("94,31") == (94, 31)


def test_extract_coords_with_label():
    from ocr import extract_coords_from_text
    assert extract_coords_from_text("坐标：94, 31") == (94, 31)


def test_extract_coords_in_context():
    from ocr import extract_coords_from_text
    assert extract_coords_from_text("在傲来国发现鬼魂 位置 94, 31 附近") == (94, 31)


def test_extract_coords_no_match():
    from ocr import extract_coords_from_text
    assert extract_coords_from_text("没有坐标的文字") is None


def test_extract_coords_picks_first():
    from ocr import extract_coords_from_text
    assert extract_coords_from_text("100,200 和 300,400") == (100, 200)


def test_preprocess_image():
    from ocr import preprocess_image
    img = Image.new("RGB", (100, 50), (255, 255, 255))
    result = preprocess_image(img)
    assert result.mode == "L"


def test_ocr_image_returns_coords():
    from ocr import ocr_image
    img = Image.new("RGB", (200, 50), (255, 255, 255))
    with patch("ocr.pytesseract.image_to_string", return_value="94, 31"):
        assert ocr_image(img) == (94, 31)


def test_ocr_image_returns_none_on_failure():
    from ocr import ocr_image
    img = Image.new("RGB", (200, 50), (255, 255, 255))
    with patch("ocr.pytesseract.image_to_string", return_value="no numbers here"):
        assert ocr_image(img) is None
