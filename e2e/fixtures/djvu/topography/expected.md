# High-Precision Positioning Unit 2.1 Student Reading: Creating Topographic Surfaces from Measured Points

Ian Lauer & Ben Crosby (Idaho State University)

*A common use of GNSS data is the creation of topographic surfaces such as in digital elevation models (DEM). Topographic models are created from the interpolation of a surface between multiple point data measurements, such as GNSS positions acquired in a kinematic survey. Kinematic surveys are ideal for this project as they allow rapid acquisition of many points across a spatially large area and the potential for repeat surveys and change detection, which is covered in Unit 2.2. Various methods for sampling design and interpolation exist and carry varying merits, dependent on the expected output. These factors strongly influence the output model and should determine survey design. This unit uses ArcMap or similar software to compare various sampling design and interpolation techniques for creating topographic surfaces from geospatial positions.*

**Introduction**

In this unit you will apply knowledge of survey design from Unit 2 along with new concepts on interpolating topography. You will be challenged to think about how survey design, including sampling and interpolation techniques, affects your final product. Once this exercise is complete, you should have a basic understanding of the concepts and a confidence in designing your own survey.

**Getting the Point**

Point data is the basis of all GNSS surveys. Points are collected one at a time and measure a position, typically in Cartesian (x, y, z) or geographic (Latitude, Longitude, and height) system. These points represent a small area, the area just under the antenna. So, how do we take point data and use it to produce maps that represent large, continuous areas?

By collecting multiple points at appropriate sample locations we can use various interpolation techniques to fill in the values between the sampled points. Depending on the type of technique used, this may be as simple as looking at the value and distance between various points or it may involve complex statistics on how the elevations of points vary with respect to each other. In all cases, we are using math to estimate all of the potential unknowns between our known points we have sampled. This is interpolation.

Figure 1. An example of an interpolation to give continuous elevations between a set of surveyed points. This interpolation uses the Triangulated Irregular Network (TIN) technique. Red is high elevation.

*Questions or comments please contact <u>education\_AT\_unavco.org</u>, January 19, 2018　 Page 1*

*Unit 2.1 Creating Topographic Surfaces from Measured Points*

**Sampling Design**

Significant thought should be contributed to sampling design in any survey. Often, a random sampling method is desired to eliminate human bias from an experimental design. Other times a structured or gridded sample is used. When creating a topographic model, we want to accurately represent some specific feature. We then design an informed sampling plan that accomplishes this goal. It is important to consider both how well the points we measure represent the topography *and* how the interpolation technique will transform the points into a surface.

We always want to collect topographic points at the highest possible density. Survey time or budget constraints often prevent this. Instead we collect points in densities that are required to accurately represent the topography present. If you have an expansive flat surface like a parking lot, you don’t need to collect points every square meter. Instead focus on the areas where there are changes in elevation or slope breaks that need to be represented in the final surface.

For example, consider a linear object like a step, a cliff, or a canyon rim with an abrupt edge. If you take measurements along the upper and lower surface, but away from the edge, the interpolation may not correctly represent the abrupt change in elevation (Figure 2).

It is important to remember that interpolation techniques such as this will work best with surfaces that maintain relatively continuous horizontal extent. Areas such as overhanging cliffs cannot be well represented by the data, although it is unlikely you would use a GNSS device to measure these. A better option in that case would be a remote sensing measurement such as structure for motion or LiDAR scans such as in the High-Resolution Topography GETSI module.

Figure 2: Careful placement of sampling positions is needed for interpolation techniques to accurately capture the surface of the object. For example, a TIN may inaccurately place triangles, which intersect the surface of an object, missing areas of the object you are trying to capture (in red above) when the sample point is taken away from the edge.

*Questions or comments please contact <u>education\_AT\_unavco.org</u>, January 19, 2018　 Page 2*
