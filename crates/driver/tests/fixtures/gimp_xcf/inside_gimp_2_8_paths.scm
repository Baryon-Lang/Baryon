; The part of record_paths.py that runs inside GIMP 2.8: saves two files with paths, which it writes
; in two ways. It uses only what the procedure browser of GIMP describes.

; Adds the path `name` to `image`, of `strokes`: each a list of whether it is closed and its points.
(define (add image name strokes)
  (let ((path (car (gimp-vectors-new image name))))
    (gimp-image-insert-vectors image path 0 0)
    (for-each
      (lambda (stroke)
        (gimp-vectors-stroke-new-from-points
          path VECTORS-STROKE-TYPE-BEZIER (length (cdr stroke)) (list->vector (cdr stroke))
          (car stroke)))
      strokes)))

(define leaf '(1 10 30 10 30 12 8 40 4 50 5.5 45 20 30 38 20 35.25 15 34))
(define line '(0 3 3 3 3 3 3 30 2 30 2 30 2))
(define box '(1 20 10 20 10 20 10 20 30 20 30 20 30 40 30 40 30 40 30 40 10 40 10 40 10))

; Saves a picture of 60 by 40 pixels with `paths`, each a name and its strokes, the topmost last.
(define (save name paths)
  (let* ((image (car (gimp-image-new 60 40 RGB)))
         (layer (car (gimp-layer-new image 60 40 RGB-IMAGE "Below" 100 NORMAL-MODE))))
    (gimp-image-insert-layer image layer 0 0)
    (gimp-drawable-fill layer WHITE-FILL)
    (for-each (lambda (path) (add image (car path) (cdr path))) paths)
    (let ((file (string-append "/work/paths/" name ".xcf")))
      (gimp-xcf-save 0 image layer file file))))

; GIMP writes them in the first way if every path has open strokes or closed ones after an open one.
(define far '(0 50 30 50 30 50 30 55 35 55 35 55 35))
(save "older" (list (cons "Leaf" (list leaf)) (cons "Mixed" (list line box))
                          (cons "Line" (list line))))
(save "older-lines" (list (cons "Two lines" (list line far)) (cons "Line" (list line))))
(save "older-vectors" (list (cons "Leaf" (list leaf)) (cons "Leaf and box" (list leaf box))
                            (cons "Two lines" (list line far)) (cons "Empty" '())))
(gimp-quit 0)
