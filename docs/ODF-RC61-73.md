# OpenDocument validation · RC61–RC73

Each version links to its GitHub comparison, Spanish test report and raw CSV. The corpus contains 38 ODT, 42 ODS and 38 ODP files. A single differing pixel disqualifies a page at 640 pixels on the long edge. These results apply to the controlled corpus.

RC61 used the ordinary save profile. From RC62 onward the table tracks the optional strict profile, which passed ODF 1.3 XML and manifest checks for 118/118 files in both save cycles. RC62 also matched 199/199 pages in fidelity mode, with 114/118 files passing ODF XML alone. RC64 restored equation editing in Impress at the cost of two exact page matches.

| Changes | Main change | Exact pages / 199 | Different pixels | Evidence |
| --- | --- | ---: | ---: | --- |
| [RC61](https://github.com/exo273/helion-suite/compare/66c5f5420d47522b4713acf759de41156e724016...b5da869500d36f8b396eeac14e2a79ba34bf137c) | Calc color interpolation and native data bars | 194 | — | [Report](RC61.es.md) · [CSV](rc61-audit.csv) |
| [RC62](https://github.com/exo273/helion-suite/compare/b5da869500d36f8b396eeac14e2a79ba34bf137c...0da833ebc8cf2dd6d2dd8e6ea86eb0a18a9fd685) | Shared save preference for fidelity or strict XML | 195 | — | [Report](RC62.es.md) · [CSV](rc62-audit.csv) |
| [RC63](https://github.com/exo273/helion-suite/compare/0da833ebc8cf2dd6d2dd8e6ea86eb0a18a9fd685...b56e18052e0a8a4270846cd0f3831ef1502d461c) | Inline MathML previews and ODT frame measurements | 197 | 6,582 | [Report](RC63.es.md) · [CSV](rc63-audit.csv) |
| [RC64](https://github.com/exo273/helion-suite/compare/b56e18052e0a8a4270846cd0f3831ef1502d461c...09051233d114ec91560dbc2c0028ecf2af34f739) | Editable equations in Impress and linked data bars in Calc | 195 | 3,150 | [Report](RC64.es.md) · [CSV](rc64-audit.csv) |
| [RC65](https://github.com/exo273/helion-suite/compare/09051233d114ec91560dbc2c0028ecf2af34f739...08afa3665962a70706afc561722449b89a0fabb8) | Symmetric formula spacing survives reopening | 195 | 3,157 | [Report](RC65.es.md) · [CSV](rc65-audit.csv) |
| [RC66](https://github.com/exo273/helion-suite/compare/08afa3665962a70706afc561722449b89a0fabb8...c54391a1495e396b43c95078d683d240f001e8be) | Adjacent Writer borders and edited MathML rows | 195 | 3,117 | [Report](RC66.es.md) · [CSV](rc66-audit.csv) |
| [RC67](https://github.com/exo273/helion-suite/compare/c54391a1495e396b43c95078d683d240f001e8be...6456205ce8e211361d778631849e1368366d33bf) | Row alignment and Calc chart refresh checks | 195 | 3,063 | [Report](RC67.es.md) · [CSV](rc67-audit.csv) |
| [RC68](https://github.com/exo273/helion-suite/compare/6456205ce8e211361d778631849e1368366d33bf...3f81b3a1d9af1d4b608ba48617cee871a64a3cec) | Transparent character borders and a pixel comparison tool | 195 | 3,041 | [Report](RC68.es.md) · [CSV](rc68-audit.csv) |
| [RC69](https://github.com/exo273/helion-suite/compare/3f81b3a1d9af1d4b608ba48617cee871a64a3cec...079023ed71eb62eb3679587f0976a7341ed7a239) | Writer border spacing restores the last differing Docs page | 196 | 2,962 | [Report](RC69.es.md) · [CSV](rc69-audit.csv) |
| [RC70](https://github.com/exo273/helion-suite/compare/079023ed71eb62eb3679587f0976a7341ed7a239...47538e74033bffe96aa90e702c492ccbcf4a1de6) | Formula sizing and gradient length | 196 | 2,469 | [Report](RC70.es.md) · [CSV](rc70-audit.csv) |
| [RC71](https://github.com/exo273/helion-suite/compare/47538e74033bffe96aa90e702c492ccbcf4a1de6...52313d978b99ce456d091393c423c0d9b991cd95) | Bar alignment and cached chart values after editing | 196 | 2,375 | [Report](RC71.es.md) · [CSV](rc71-audit.csv) |
| [RC72](https://github.com/exo273/helion-suite/compare/52313d978b99ce456d091393c423c0d9b991cd95...62a1c12ad0ca52f6482d0a3200df7826bc214203) | Gradient start tint and comparisons at three resolutions | 196 | 2,181 | [Report](RC72.es.md) · [CSV](rc72-audit.csv) |
| [RC73](https://github.com/exo273/helion-suite/compare/62a1c12ad0ca52f6482d0a3200df7826bc214203...be6c60ef684d2318921f55d850fb548c15776bfd) | Wider gradient bars and formula frame measurements | 196 | 2,174 | [Report](RC73.es.md) · [CSV](rc73-audit.csv) |

A dash indicates that pixel totals were not recorded. RC61 and RC62 show the first controlled comparison. From RC63 both strict saves have the same per-file pixel counts and extracted text matches the originals.

## RC73 limits

The remaining pages are page 2 of `conditional.ods` and page 1 of both `math.odp` and `fdo77027.odp`. At 1920 pixels the data bar page gained 71 differing pixels even as its total RGB error fell. Impress 24.2 narrowed both frames on import. Both formulas remained editable in 24.2 and 26.8 alpha.

[Reproduce the checks](../tools/odf-audit/README.md) · [Workspace tests](VALIDATION.md) · [Earlier results](OPENDOCUMENT.md)
