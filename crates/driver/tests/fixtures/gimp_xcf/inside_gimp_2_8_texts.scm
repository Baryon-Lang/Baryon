; The part of record_texts.py that runs inside GIMP 2.8: saves a file with two text layers. It uses
; only what the procedure browser of GIMP describes.

(let* ((image (car (gimp-image-new 160 120 RGB)))
       (first (car (gimp-text-layer-new image "Hxp\n\"jf\" é" "DejaVu Sans Bold" 24 UNIT-PIXEL)))
       (second (car (gimp-text-layer-new image "Points" "Sans" 12 UNIT-POINT))))
  (gimp-image-set-resolution image 144 144)
  (gimp-image-insert-layer image first 0 0)
  (gimp-image-insert-layer image second 0 0)
  (gimp-layer-set-offsets first 7 9)
  (gimp-layer-set-offsets second 60 70)
  (gimp-text-layer-set-color first '(255 128 0))
  (gimp-text-layer-set-justification first TEXT-JUSTIFY-RIGHT)
  (gimp-text-layer-set-line-spacing first 2.5)
  (gimp-xcf-save 0 image first "/work/texts/older.xcf" "/work/texts/older.xcf"))
(gimp-quit 0)
