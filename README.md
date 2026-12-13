<h1 align="center">Graphpad Prism - Statistical Analysis and Scientific Graphing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Graphpad Prism - nonlinear regression, dose-response curves, scientific graphing, curve fitting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Graphpad Prism on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Setup Button</h2>
​
<p align="center">
  <a href="https://khaledortiz15.github.io/graphpad-prism/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Graphpad Prism

GraphPad Prism is a statistical analysis and scientific graphing application from Dotmatics (formerly GraphPad Software). It combines data tables, nonlinear regression fitting, dose-response analysis, and publication-ready chart formatting in one Windows desktop program used mainly in life sciences research.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.5 GHz dual-core | 2.5 GHz quad-core or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 9 compatible display | 1920x1080 or higher resolution |
| Storage | 500 MB free space | 2 GB free space, SSD |
| Prism files | .pzfx and .pzf project support | Shared network project folder |

## Recipes

### Recipe 1: Fit a dose-response curve from XY data

Turn concentration and response columns into a fitted sigmoidal curve.

1. Open a New Data Table and XY, enter concentrations in X and responses in Y.
2. Click Analyze, choose Nonlinear regression, and pick Dose-response - Stimulation.
3. Select the four-parameter logistic equation and click OK.
4. Read EC50 and Hill slope from the Results sheet, then check the fit on the graph.

**Gotcha:** Log-transform X values with Analyze > Transform before fitting if you entered raw concentrations, since most built-in dose-response equations expect log(X).

### Recipe 2: Compare two groups with a t test

Run an unpaired t test and read the P value with confidence intervals.

1. Enter each group in a separate column of a Column data table.
2. Click Analyze, then t tests (and nonparametric tests).
3. Choose unpaired t test and select the Welch correction if variances differ.
4. Click OK and open the Results sheet for the P value and mean difference.

**Gotcha:** Prism defaults to the unpaired test, so switch to paired only when rows represent matched subjects.

### Recipe 3: Format a graph for journal submission

Produce a chart matching a journal's figure width and font rules.
​
1. Double-click any axis to open Format Axes and set line thickness and tick direction.
2. Use Change > Graph Family to pick a journal-style theme, or set fonts manually.
3. Drag the plot area edge to the target column width, for example 85 mm single column.
4. Export with File > Export Graph as TIFF at 300 dpi or higher.

**Gotcha:** Export at the physical size you intend to print, because resizing a TIFF afterward slides fonts and markers off the required spec.

### Recipe 4: Add error bars from replicate columns

Plot mean with SD or SEM from side-by-side replicate data.

1. Use a Column table with one subcolumn per replicate in each group.
2. Click Analyze, then Column statistics, and compute mean, SD, and SEM.
3. Go to Change > Graph Type and select the error bar style.
4. Pick Mean with SD or Mean with SEM in Format Graph under the error bar tab.

**Gotcha:** Error bars read from the plotted data, so re-run the analysis after editing any replicate value or the graph will not update.

### Recipe 5: Run a two-way ANOVA on grouped data

Test two factors plus their interaction across grouped conditions.

1. Enter data in a Grouped table with factor levels as rows and columns.
2. Click Analyze, choose Two-way ANOVA, and select the mixed-effects model.
3. Set the multiple comparison method, for example Tukey, on the Options tab.
4. Open the Results sheet and review main effects and the interaction table.

**Gotcha:** Leave empty cells as truly empty rather than typing zero, or Prism treats the missing replicate as a real value of 0.

### Recipe 6: Export a data table and graph to PowerPoint

Move a finished figure and its source data into slides.

1. Select the graph sheet, then choose File > Send Graph to PowerPoint.
2. Pick the slide layout and insert the graph as an editable object.
3. Repeat with File > Send Table to PowerPoint for the matching data.
4. Save the .pzfx project alongside the deck so the figure can be regenerated.

**Gotcha:** Editable PowerPoint objects keep Prism formatting, but resizing them in PowerPoint can break axis spacing, so lock the aspect ratio.

## FAQ

### How does Prism handle missing values in a nonlinear fit?

Empty cells are excluded from the fit by default, while a typed zero is treated as data. Check the Data sheet for accidental zeros before interpreting an R-squared.

### Can I reuse one analysis across several data sets?

Yes, use Analyze > Analyze Data to apply the same settings to multiple data sets, and the Results sheets regenerate automatically when the source data changes.

### What is the difference between a .pzfx and a .pzf file?
​
.pzfx is the XML-based project format for current Prism versions, and .pzf is the older binary format. Prism opens both but saves new work as .pzfx.

### Does Prism support scripting or automation?

Prism includes a scripting interface and can be driven through COM automation, which lets you batch-generate graphs from external data in Windows tools.

## Notes

GraphPad Prism is a registered trademark of Dotmatics (formerly GraphPad Software). Windows is a trademark of Microsoft Corporation. Screenshots, menu names, and dialog labels may differ between Prism versions; consult the installed release notes for exact behavior.

<!-- m:7c4accc8ca -->

