; The part of record_notes.py that runs inside GIMP 2.8: opens a photograph and saves it as an XCF
; file. It uses only what the procedure browser of GIMP describes.

(let* ((image (car (file-jpeg-load 1 "/work/notes/notes.jpg" "notes.jpg")))
       (layer (car (gimp-image-get-active-layer image))))
  (gimp-xcf-save 0 image layer "/work/notes/older.xcf" "older.xcf"))
(gimp-quit 0)
