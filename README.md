<h1 align="center">Snapgene - Molecular Cloning and Plasmid Mapping Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7c3aed?style=flat&labelColor=161b22" alt="Version 2026.1"></p>
​
<p align="center"><i>Snapgene - plasmid maps, in-silico cloning, sequence alignment, DNA visualization</i></p>

<p align="center"><img src="./assets/cover.png" alt="Snapgene on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Start the Installer</h2>

<p align="center">
  <a href="https://martinmahmoud515.github.io/snapgene/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Snapgene
​
Snapgene is molecular biology software from Snapgene (GSL Biotech) for Windows desktop. It is used for plasmid map creation, in-silico cloning simulation, Sanger sequencing alignment, and DNA sequence visualization in research and teaching labs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 2.1 capable display | Dedicated GPU with OpenGL 3.3 |
| Storage | 500 MB free disk space | 2 GB free SSD space |
| Sequence files | GenBank, FASTA, AB1 access | GenBank, FASTA, AB1, .dna, SCF |

## Recipes

### Recipe 1: Import a plasmid from GenBank and clean the map

Load a published sequence and reduce it to readable features.

1. Choose File > Open and select the `.gb` or `.gbk` file from Addgene or NCBI.
2. In the map view, right-click any unwanted feature and choose Delete Feature.
3. Use View > Show Features to hide categories you do not need, such as source or misc features.
4. Choose File > Save As and store the file as a `.dna` file for editing later.

**Gotcha:** GenBank files often carry many auto-annotated features; deleting them before saving keeps the map readable but loses provenance, so keep the original `.gb` copy.

### Recipe 2: Simulate a restriction digest

Predict fragment sizes before running a gel.

1. Open your plasmid and choose Enzymes > Choose Enzymes.
2. Tick the enzymes or enzyme set you plan to use, then click OK.
3. Switch the map to Linear view and read the fragment sizes from the enzyme labels.
4. Choose View > Show Gel or use the gel icon to display a simulated agarose gel.

**Gotcha:** A single-cut enzyme on a circular plasmid yields one band of full plasmid length, not two fragments, so confirm circular versus linear topology first.

### Recipe 3: Perform an in-silico Gibson Assembly

Check junction overhangs and order primers with confidence.

1. Select the insert and vector sequences and choose Actions > Gibson Assembly.
2. Set the overlap length, typically 20 to 40 bp, in the Gibson Assembly dialog.
3. Review the assembled construct map and confirm the junction sequences are in frame.
4. Click the primers tab and export the designed primer list as a CSV.

**Gotcha:** Overlaps that fall in a repetitive region can misalign silently; inspect each junction base by base rather than trusting the auto-picked overlap.

### Recipe 4: Align Sanger sequencing reads to a reference

Verify a cloned construct against its expected sequence.

1. Choose File > Open and load the `.ab1` chromatogram files along with the reference plasmid.
2. Select all sequences and choose Tools > Align > Align Sequences.
3. In the alignment view, scan for mismatches highlighted against the reference.
4. Use the chromatogram panel to confirm any flagged base is a real peak, not a miscall.

**Gotcha:** Low-quality tails at read ends produce false mismatches; trim the first and last 20 to 30 bases before judging a variant.

### Recipe 5: Design primers for a PCR insert with overhangs

Add restriction sites or homology arms to a PCR product.

1. Open the template and choose Actions > PCR.
2. Select the forward and reverse primer binding regions on the sequence.
3. In the primer dialog, append the restriction site or overhang sequence to each 5 prime end.
4. Check the melting temperature readout and adjust primer length until both primers are within 2 degrees Celsius.
5. Export the primer list with Actions > Copy Primer Sequences.

**Gotcha:** Appending a restriction site directly to the binding region can drop the Tm below usable range; add a 4 to 6 base clamp upstream of the site.

### Recipe 6: Convert a sequence file to FASTA for a database submission

Produce a clean FASTA record from your annotated construct.

1. Open the `.dna` file and confirm the feature annotations are correct.
2. Choose File > Export > Export as FASTA.
3. Select whether to export the full sequence or only selected features.
4. Set the line width and header format, then save the `.fasta` file.

**Gotcha:** FASTA export drops all feature annotations, so export a GenBank file alongside it if the receiving database needs annotation data.

## FAQ

### How do I open a Snapgene .dna file in another program?

Use File > Export to save the construct as GenBank or FASTA, which most sequence editors and databases accept. Native `.dna` files are proprietary to Snapgene.

### Can Snapgene read chromatogram files from any sequencer?

It reads standard `.ab1` and `.scf` files from common Sanger platforms. Files with unusual dye sets may display color channels incorrectly and need manual adjustment.

### Does Snapgene work offline?

Yes, the desktop application runs fully offline once activated. License verification happens periodically, so connect to the network occasionally to keep activation current.

### How do I share a plasmid map with a collaborator who lacks Snapgene?

Export as GenBank plus a PDF of the map, or use File > Export > Snapgene Map Image. Both formats open without the application.

## Notes

Snapgene is a registered trademark of GSL Biotech LLC. Windows is a trademark of Microsoft Corporation. This page is an independent informational resource and is not affiliated with or endorsed by GSL Biotech.

<!-- m:107c868e10 -->
