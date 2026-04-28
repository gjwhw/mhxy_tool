# -*- mode: python ; coding: utf-8 -*-
import os

block_cipher = None

BASE = os.path.abspath('.')

a = Analysis(
    ['timer.py'],
    pathex=[],
    binaries=[],
    datas=[
        (os.path.join(BASE, 'ui'), 'res/ui'),
        (os.path.join(BASE, 'icon.ico'), 'res'),
    ],
    hiddenimports=[
        'pywebview',
        'keyboard',
        'pystray',
        'PIL',
        'clr_loader',
        'pythonnet',
    ],
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=[],
    win_no_prefer_redirects=False,
    win_private_assemblies=False,
    cipher=block_cipher,
    noarchive=False,
)

pyz = PYZ(a.pure, a.zipped_data, cipher=block_cipher)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.zipfiles,
    a.datas,
    [],
    name='mhxy-timer',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    console=False,
    icon=os.path.join(BASE, 'icon.ico'),
    uac_admin=True,
    uac_uiaccess=False,
)
