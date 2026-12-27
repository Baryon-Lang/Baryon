//! `images.captions` (roadmap 4.8.24.1): what a photographer writes about a picture read, written,
//! kept by an `Editor` and damaged, and the reference page's programs.

use super::images::page_holds;
use super::images_maths::printed_beside;
use std::io;

/// Every form in every kind of file says the same as Pillow put there, what is written is read
/// again, and an editor keeps it without the place. Damaged files never stop a program.
#[test]
fn captions_are_read_written_and_kept() -> io::Result<()> {
    let found = printed_beside(
        "images-captions",
        include_str!("../fixtures/images/captions.byn"),
        &[],
        &["captions.npy", "captions_sizes.npy"],
    )?;
    assert_eq!(found, PRINTED);
    Ok(())
}

/// What `captions.byn` prints.
const PRINTED: &str = "\
0 1464 Caption(title='Morning fog', headline='Fog & \"ships\" > all', description='Line one\\nline <two> 日本 🌊', alt_text='', creators=['Ada Example', 'Bo Ødegaard'], creator_title='', credit='', source='', copyright='© 2026 Ada &unknown; é', usage_terms='', rights_url='https://example.org/r?a=1&b=2', instructions='', job_id='', writer='', keywords=['fog', 'a<b'], rating=4, digital_source_type='', sublocation='', city='Bergen', state='', country='', country_code='NO', translations=[('dc:title', 'de', 'Nebel')])
1 1464 the same
2 1464 the same
3 1464 the same
4 1464 the same
5 0 Caption(title='Old títle', headline='Head', description='caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption caption end.', alt_text='', creators=['Eve'], creator_title='', credit='', source='', copyright='© Eve', usage_terms='', rights_url='', instructions='', job_id='', writer='', keywords=['one', 'two'], rating=0, digital_source_type='', sublocation='', city='Oslo', state='', country='', country_code='', translations=[])
6 0 the same
7 0 the same
8 0 Caption(title='Fenster 🌊', headline='', description='In the camera', alt_text='', creators=['Cy', 'Dee'], creator_title='', credit='', source='', copyright='Editor', usage_terms='', rights_url='', instructions='', job_id='', writer='', keywords=['red', 'blue'], rating=0, digital_source_type='', sublocation='', city='', state='', country='', country_code='', translations=[])
9 0 the same
10 0 the same
11 0 none
True True False
0 409 2480
png True (5, 3)
jpg True (5, 3)
jpeg True (5, 3)
webp True (5, 3)
tif True (5, 3)
tiff True (5, 3)
True
True
none
a .bmp file has no room for XMP: use PNG, JPEG, TIFF or WebP
a JPEG file has room for 65,502 bytes of XMP, not 65,503
65502 (5, 3)
jpg True False False
png True False False
webp True False False
tif True False False
True True
none
none
0
jpg True False False
{'ImageDescription': 'In the camera', 'Model': 'B1', 'Artist': 'Gus Å; Hal', 'ExposureTime': '1, 250'} False
png True False False
{'ImageDescription': 'In the camera', 'Model': 'B1', 'Artist': 'Gus Å; Hal', 'ExposureTime': '1, 250'} False
webp True False False
{'ImageDescription': 'In the camera', 'Model': 'B1', 'Artist': 'Gus Å; Hal', 'ExposureTime': '1, 250'} False
tif True False False
{'ImageDescription': 'In the camera', 'Model': 'B1', 'Artist': 'Gus Å; Hal', 'ExposureTime': '1, 250'} False
True True
{'ImageDescription': 'In the camera', 'Model': 'B1', 'Artist': 'Gus Å; Hal', 'ExposureTime': '1, 250', 'GPSLatitudeRef': 'N', 'GPSLatitude': '60, 23, 1'}
none
0
['Cy', 'Dee'] Cy; Dee
True True
True
damaged: 720
";

/// The programs of the reference page print what the page shows.
#[test]
fn the_page_of_captions_holds() -> io::Result<()> {
    page_holds(
        "image-captions",
        include_str!("../../../../docs/reference/image-captions.md"),
        2,
    )
}
