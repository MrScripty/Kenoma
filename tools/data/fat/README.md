# Fat data processing (research round F2)

Scripts that computed the rows of `reference/measurements/g_multi_arm_fat_thickness_open_data_r9b.csv`
and the MULTIS cross-section shares in `g_multi_arm_fat_distribution_r9b.csv`
(report `docs/plans/accurate-arm-baseline/reports/r9b-fat-layers.md`). Standard library only.

- `multis_fetch.py OUT_DIR` downloads the MULTIS in vivo subject configurations and the upper- and
  lower-arm manual thickness XMLs from the open archive (CC BY 4.0, `neumann2018`, `schimmoeller2020`).
- `multis_parse.py`, `multis_stats.py`, `multis_section_share.py` read them and print the thickness
  statistics by site, sex, age and BMI, the regression, and the share of the cross-section.
- `sio_fetch.py`, `tiff16.py`, `sio_thickness.py`, `sio_rows.py` take the label images of the SIO
  Visible Human Male segmentation (CC BY 4.0 labels; the images themselves are under NLM's terms)
  by range request from its archive and measure the lumped soft-tissue layers.

The downloaded data are not committed. Run the scripts with `python3 -I`, keeping downloads in their
own directory.
