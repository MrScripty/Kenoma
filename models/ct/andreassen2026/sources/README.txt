Project Description
This work was performed at Mayo Clinic in Rochester, MN, USA.

It is part of a bigger project to use four-dimensional computed tomography data to develop and calibrate computational models of the human hand
and wrist for recreating joint dynamics, with the ultimate goal being to improve the diagnosis and treatment of soft-tissue injuries of the hand
and wrist. The work is funded by several NIH grants, as well as internal funding from Mayo Clinic. The project includes a data collected from a
previous study on in vivo healthy controls collected with previous IRB approval (NCT03193996) using a combination of static computed tomography
(3DCT) and dynamic computed tomography (4DCT = 3DCT + time). In this case, a subset of three asymptomatic individuals from that dataset were used.
A novel computational workflow was used that combined non-linear morphing algorithms based on generalized regression neural networks (GRNNs)
with algorithmic techniques to automatically create computational finite element models of each individuals native geometries. This workflow was
applied to the three asymptomatic participants to develop models with personalized wrist bone geometries and material properties. Each model was
then used with an optimization routine as well as a Monte Carlo (MC) analysis to demonstrate the utility of these models towards developing Digital
Twins and for in silico clinical trials.

In total the work has provided the raw geometries and kinematics for the three participants, the calibrated computational model for Participant 2,
and the working MATLAB code to develop new personalized models from the original bony geometries. This work is shared with IRB approval (25-012254).

This repository contains all of the raw data including the geometries and the kinematics for the three participants.
******************************************************************************************************************************************************
Licensing
This work is provided under a Creative Commons Attribution 4.0 International. You are free to use the work for your own purposes; however, we ask
that you cite the work that made it possible:

Thor E. Andreassen, Taylor P. Trentadue, Andrew R. Thoreson, Kai-Nan An, Sanjeev Kakar, Kristin D. Zhao, "Rapid Development of Efficient
Participant-Specific Computational Models of the Wrist", arXiv, 25 May 2025, DOI: 10.48550/arXiv.2505.19282

and

Thor E. Andreassen, Taylor P. Trentadue, Andrew R. Thoreson, Kai-Nan An, Sanjeev Kakar, Kristin D. Zhao, "Rapid Personalized Computational
Modeling of the Wrist - Data", Zenodo, 14 January 2026, DOI: 10.5281/zenodo.18166549
******************************************************************************************************************************************************

File Contents and Structure
Data is provided for Participant 2 with the following structure

Geometries
	Raw
		Stereolithography (.stl) files containing the surface geometries for the bones of the participant as segmented from the static CT scan.
			NOTE: these files are reported in ASCII format
			Files using the following naming convention: "Participant_*NAME*_R_*BONE*_Ac.stl"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*BONE*" refers to the name of the bone in that file, such as "Capitate"

	Smoothed
		Stereolithography (.stl) files containing the surface geometries for the bones of the participant following smoothing to remesh the files
		to a consistent mesh element size. NOTE: these files are reported in Binary format
			Files using the following naming convention: "Participant_*NAME*_R_*BONE*_Ac_Smooth.stl"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*BONE*" refers to the name of the bone in that file, such as "Capitate"

Kinematics
	Resisted
		Video files (.mp4) showing the correct motion for the given bones in view of the 4DCT trial in three planes of motion
			Files using the following naming convention: "Participant_*NAME*_R_*MOTION*_View_*PLANE*.mp4"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*MOTION*" refers to the individual motion, in this case "Resisted"
				"*PLANE*" refers to the view plane for the given video, such as "1" for the dorsal-volar view
		Comma separated files (.csv) containing the 4 x 4 transformation matrices from the local coordinate system of the geometries
		to the global coordinate system of the radius at each timepoint for a given bone. The correct alignment of the bone at each
		timepoint is obtained by taking the 4 x 4 transformation matrix at each time point and pre-multiplying by all the vertices of
		the bone from the geometry folder for the given bone. Transformations are reported as individual rows, with the row including
		each relative index of the corresponding 4 x 4 motion.
			Files using the following naming convention: "Participant_*NAME*_R_*MOTION*_Transformation_Matrices_*BONE*.csv"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*MOTION*" refers to the individual motion, in this case "Resisted"
				"*BONE*" refers to the name of the bone in that file, such as "Capitate"
		MATLAB data file (.dat) containing a structure array containing the name and the 4 x 4 transformation matrices from the
		local coordinate system of the geometries to the global coordinate system of the radius at each timepoint for all bones.
		The correct alignment of the bone at each timepoint is obtained by taking the 4 x 4 transformation matrix at each time point
		and pre-multiplying by all the vertices of the bone from the geometry folder for the given bone.
			Files using the following naming convention: "Participant_*NAME*_R_*MOTION*_Transformation_Matrices.csv"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*MOTION*" refers to the individual motion, in this case "Resisted"
	Unresisted
		Video files (.mp4) showing the correct motion for the given bones in view of the 4DCT trial in three planes of motion
			Files using the following naming convention: "Participant_*NAME*_R_*MOTION*_View_*PLANE*.mp4"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*MOTION*" refers to the individual motion, in this case "Unresisted"
				"*PLANE*" refers to the view plane for the given video, such as "1" for the dorsal-volar view
		Comma separated files (.csv) containing the 4 x 4 transformation matrices from the local coordinate system of the geometries
		to the global coordinate system of the radius at each timepoint for a given bone. The correct alignment of the bone at each
		timepoint is obtained by taking the 4 x 4 transformation matrix at each time point and pre-multiplying by all the vertices of
		the bone from the geometry folder for the given bone. Transformations are reported as individual rows, with the row including
		each relative index of the corresponding 4 x 4 motion.
			Files using the following naming convention: "Participant_*NAME*_R_*MOTION*_Transformation_Matrices_*BONE*.csv"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*MOTION*" refers to the individual motion, in this case "Unresisted"
				"*BONE*" refers to the name of the bone in that file, such as "Capitate"
		MATLAB data file (.mat) containing a structure array containing the name and the 4 x 4 transformation matrices from the
		local coordinate system of the geometries to the global coordinate system of the radius at each timepoint for all bones.
		The correct alignment of the bone at each timepoint is obtained by taking the 4 x 4 transformation matrix at each time point
		and pre-multiplying by all the vertices of the bone from the geometry folder for the given bone.
			Files using the following naming convention: "Participant_*NAME*_R_*MOTION*_Transformation_Matrices.csv"
				"*NAME*" refers to the individual de-identified participant number, such as "2"
				"*MOTION*" refers to the individual motion, in this case "Unresisted"