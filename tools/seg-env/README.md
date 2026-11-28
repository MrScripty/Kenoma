# Segmentation environment (`.tools/seg-env`)

Owner-approved 2026-11-28 (R22a item 2). Python 3.12 environment for the own-mesh pipeline's CPU stages (CT bone segmentation, registration): SimpleITK 2.5.8, itk-elastix 0.25.4 (ITK 5.4.8), scipy 1.18.1, scikit-image 0.26.0, nibabel 5.5.0, numpy 2.5.5. All dependencies are Apache-2.0, BSD, MIT, HPND (Pillow) or PSF licensed.

- Rebuild: `tools/seg-env/install.sh` (uv, `--require-hashes` from `requirements.lock`; cache in `.tools/uv-cache`).
- Use: `.tools/seg-env/bin/python -I script.py <paths>`; never run code from inside downloaded data.
- Installed size: 2.0 GB (R22a estimated 0.5 GB; the ITK wheels are larger than estimated).
- Not installed (owner, 2026-11-28: not for now): the GPU environment, ShapeWorks, 3D Slicer, TotalSegmentator.
