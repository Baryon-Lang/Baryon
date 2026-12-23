; The part of record_older.py that runs inside GIMP 2.8: puts layers together in the modes of that
; time, saves them as XCF files and what is seen of them as PNG files. It uses only what the
; procedure browser of GIMP describes.

(define (path name) (string-append "/work/xcf/" name))

; A layer made of the picture `file`, put on top in `parent`, which is 0 for none.
(define (add image parent file name mode opacity x y)
  (let ((layer (car (gimp-file-load-layer RUN-NONINTERACTIVE image (path file)))))
    (gimp-image-insert-layer image layer parent 0)
    (gimp-item-set-name layer name)
    (gimp-layer-set-mode layer mode)
    (gimp-layer-set-opacity layer opacity)
    (gimp-layer-set-offsets layer x y)
    layer))

(define (group image parent name mode opacity)
  (let ((layer (car (gimp-layer-group-new image))))
    (gimp-image-insert-layer image layer parent 0)
    (gimp-item-set-name layer name)
    (gimp-layer-set-mode layer mode)
    (gimp-layer-set-opacity layer opacity)
    layer))

(define (save image name)
  (gimp-xcf-save 0 image (car (gimp-image-get-active-drawable image))
                 (path (string-append name ".xcf")) name)
  (let ((seen (car (gimp-layer-new-from-visible image image "seen"))))
    (gimp-image-insert-layer image seen 0 0)
    (file-png-save-defaults RUN-NONINTERACTIVE image seen
                            (path (string-append name ".png")) name)))

; Each mode on its own part of the ground: 0 is Normal, and 3 to 21 are those that mix.
(define (tiles image parent opacity)
  (let loop ((mode 0) (place 0))
    (if (< mode 22)
        (if (or (= mode 1) (= mode 2))
            (loop (+ mode 1) place)
            (begin
              (add image parent "tile.png" (string-append "Mode " (number->string mode)) mode
                   opacity (* 14 (modulo place 5)) (* 13 (quotient place 5)))
              (loop (+ mode 1) (+ place 1)))))))

(define (modes)
  (let ((image (car (gimp-image-new 70 66 RGB))))
    (add image 0 "ground.png" "Ground" NORMAL-MODE 100 0 0)
    (tiles image 0 80)
    (save image "older-modes")))

(define (stack)
  (let* ((image (car (gimp-image-new 70 66 RGB)))
         (ground (add image 0 "ground.png" "Ground" NORMAL-MODE 100 0 0))
         (outer (group image 0 "Group" MULTIPLY-MODE 80))
         (first (add image outer "tile.png" "Over the edge" NORMAL-MODE 60 -5 -4))
         (inner (group image outer "Inner" NORMAL-MODE 50))
         (second (add image inner "tile.png" "In both" NORMAL-MODE 100 3 2))
         (third (add image inner "tile.png" "Screen" SCREEN-MODE 100 8 6))
         (masked (add image 0 "tile.png" "Masked" NORMAL-MODE 90 30 30))
         (hidden (add image 0 "tile.png" "Hidden" NORMAL-MODE 100 0 40))
         (mask (car (gimp-layer-create-mask masked ADD-COPY-MASK))))
    (gimp-layer-add-mask masked mask)
    (gimp-item-set-visible hidden FALSE)
    (save image "older-stack")))

(define (gray)
  (let ((image (car (gimp-image-new 70 66 RGB))))
    (add image 0 "ground.png" "Ground" NORMAL-MODE 100 0 0)
    (gimp-image-convert-grayscale image)
    (tiles image 0 80)
    (save image "older-gray")))

(define (indexed)
  (let ((image (car (gimp-image-new 70 66 RGB))))
    (add image 0 "ground.png" "Ground" NORMAL-MODE 100 0 0)
    (add image 0 "tile.png" "Tile" NORMAL-MODE 100 20 20)
    (gimp-image-convert-indexed image NO-DITHER MAKE-PALETTE 30 FALSE FALSE "")
    (save image "older-indexed")))

(modes)
(stack)
(gray)
(indexed)
(gimp-quit 0)
