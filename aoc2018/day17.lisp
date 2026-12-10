(in-package :aoc18)

(defstruct clay
  (xstart 0 :type fixnum)
  (xend 0 :type fixnum)
  (ystart 0 :type fixnum)
  (yend 0 :type fixnum))

(defun parse-clay-line (line)
  (let ((x (cl-ppcre:register-groups-bind
	       ((#'parse-integer x ystart yend))
	       ("x=(.*), y=(.*)\\.\\.(.*)" line)
	     (make-clay :xstart x :xend x :ystart ystart :yend yend)))
	(y (cl-ppcre:register-groups-bind
	       ((#'parse-integer y xstart xend))
	       ("y=(.*), x=(.*)\\.\\.(.*)" line)
	     (make-clay :ystart y :yend y :xstart xstart :xend xend))))
    (or x y)))

(defun parse-day17-input (path)
  (mapcar #'parse-clay-line (read-lines path)))

(defparameter *spring* (make-cord :x 500 :y 0))

(defun clay-bounding-box (clay-cords point)
  (let ((xmin (if point (cord-x point) most-positive-fixnum))
	(xmax (if point (cord-x point) most-negative-fixnum))
	(ymin (if point (cord-y point) most-positive-fixnum))
	(ymax (if point (cord-y point) most-negative-fixnum)))
    (loop for cord being the hash-key of clay-cords using (hash-value c) when (equalp c #\#) do
	 (with-slots (x y) cord
	   (setf xmin (min xmin x))
	   (setf xmax (max xmax x))
	   (setf ymin (min ymin y))
	   (setf ymax (max ymax y))))
    (list xmin xmax ymin ymax)))

(defun clay-to-map (clay)
  (let ((m (make-hash-table :test #'equalp)))
    (loop for c in clay do
	 (with-slots (xstart xend ystart yend) c
	   (loop for x from xstart to xend do
		(loop for y from ystart to yend do
		     (setf (gethash (make-cord :x x :y y) m) #\#)))))
    m))

(defparameter *print-rows* most-positive-fixnum)

(defun draw-clay (clay-map &optional (seen (make-hash-table :test #'equal)))
  (let* ((box (clay-bounding-box clay-map *spring*))
	 (xmin (1- (nth 0 box)))
	 (xmax (1+ (nth 1 box)))
	 (ymin (1- (nth 2 box)))
	 (ymax (1+ (nth 3 box))))
    (loop for y from ymin to (min ymax (+ ymin *print-rows*)) do
	 (loop for x from xmin to xmax do
	      (let* ((cord (make-cord :x x :y y))
		     (tile (gethash cord clay-map #\Space)))
		(cond
		  ((equalp cord *spring*) (format t "+"))
		  ((equalp tile #\~) (format t "~a" tile))
		  ((gethash cord seen) (format t "|"))
		  (t (format t "~a" tile)))))
	 (format t "~%"))))

(defparameter *down* (make-cord :x 0 :y 1))
(defparameter *left* (make-cord :x -1 :y 0))
(defparameter *right* (make-cord :x 1 :y 0))

(defun is-sand (clay-map pos)
  (not (gethash pos clay-map)))

(defun can-spawn-water (clay-map seen pos)
  (and (is-sand clay-map pos) (not (gethash pos seen))))

(defun can-flow (clay-map seen pos)
  (let ((down (move-coord pos *down*))
	(left (move-coord pos *left*))
	(right (move-coord pos *right*)))
    (when (is-sand clay-map down)
      (return-from can-flow (list down)))
    (remove nil
	    (list (when (can-spawn-water clay-map seen left) left)
		  (when (can-spawn-water clay-map seen right) right)))))

(defun in-bounding (bbox pos)
  (let ((xmin (nth 0 bbox))
	(xmax (nth 1 bbox))
	(ymin (nth 2 bbox))
	(ymax (nth 3 bbox)))
    (with-slots (x y) pos
      (and (>= x xmin) (<= x xmax) (>= y ymin) (<= y ymax)))))

(defun all-cant-flow (clay seen water)
  (loop for w in water always (not (can-flow clay seen w))))

(defun is-water (map pos)
  (equalp #\~ (gethash pos map)))

(defun is-blocked (map pos)
  (or (not (is-sand map pos)) (is-water map pos)))

(defun blocked-in-direction (map pos dir)
  (let ((current pos))
    (loop do
	 (when (not (is-blocked map (move-coord current *down*)))
	   (return-from blocked-in-direction nil))
	 (when (is-blocked map (move-coord current dir))
	   (return-from blocked-in-direction t))
	 (setf current (move-coord current dir)))))

(defun fill-water (map start)
  (let ((current start))
    (loop while (not (equalp #\# (gethash current map))) do
	 (setf (gethash current map) #\~
	       current (move-coord current *left*)))
    (setf current start)
    (loop while (not (equalp #\# (gethash current map))) do
	 (setf (gethash current map) #\~
	       current (move-coord current *right*)))))

(defun should-become-water (map pos seen)
  (let ((left  (move-coord pos *left*))
	(right  (move-coord pos *right*))
	(down (move-coord pos *down*))
	(dir nil))
    (when (or (gethash down seen) (is-sand map down))
      (return-from should-become-water nil))
    (cond
      ((is-blocked map left) (setf dir *right*))
      ((is-blocked map right) (setf dir *left*)))
    (unless dir
      (return-from should-become-water nil))
    (and (blocked-in-direction map pos *left*)
	 (blocked-in-direction map pos *right*))))

(defun make-empty-seen ()
  (make-hash-table :test #'equalp))

(defun simulate-one-water (map water bbox &optional (s (make-empty-seen)))
  (let ((clay map)
	(seen (alexandria:copy-hash-table s))
	(current water))
    (loop do
	 (when (gethash current seen)
	   (return (values clay seen nil)))
	 (setf (gethash current seen) t)
	 (unless (in-bounding bbox current)
	   (return-from simulate-one-water (values clay seen)))
	 (let ((next (can-flow clay seen current)))
	   (cond
	     ((= 0 (length next))
	      (when (should-become-water clay current seen)
		(fill-water clay current)
		(return-from simulate-one-water (values clay seen))))
	     ((= 1 (length next))
	      (setf current (car next)))
	     ((< 1 (length next))
	      (loop for n in next do
		   (multiple-value-bind
			 (new-clay new-seen)
		       (simulate-one-water clay n bbox seen)
		     (setf seen new-seen
			   clay new-clay)))))))))

(defun count-water (clay)
  (let ((water (make-hash-table :test #'equal)))
    (loop for p being the hash-key of clay using (hash-value c) do
	 (when (equalp #\~ c)
	   (setf (gethash p water) t)))
    (remhash *spring* water)
    (hash-table-count water)))

(defun simulate-water-turns (clay-map water turns)
  (let ((current-map (alexandria:copy-hash-table clay-map))
	(box (clay-bounding-box clay-map *spring*))
	(seen nil)
	(total-water 0))
    (setf (nth 0 box) 0)
    (block outer
      (loop for turn from 1 to turns do
	   (multiple-value-bind (clay seen-next)
	       (simulate-one-water current-map water box)
	     (let ((next-water (count-water clay)))
	       (when (= total-water next-water)
		 (return-from simulate-water-turns (values clay seen-next)))
	       (setf current-map clay
		     seen seen-next
		     total-water next-water)))))
    (draw-clay current-map seen)
    (values current-map seen)))

(defun solve-day17 (input)
  (let* ((bbox (clay-bounding-box input nil))
	 (ymin (nth 2 bbox))
	 (ymax (nth 3 bbox))) 
    (multiple-value-bind (clay seen)
	(simulate-water-turns input *spring* 10000)
      (let ((water (make-hash-table :test #'equalp))
	    (flow (make-hash-table :test #'equalp)))
	(loop for p being the hash-key of clay using (hash-value c) do
	     (when (equalp #\~ c)
	       (setf (gethash p water) t)))
	(loop for p being the hash-key of seen do
	     (if (and (<= (cord-y p) ymax) (>= (cord-y p) ymin) (not (gethash p water)))
		 (setf (gethash p flow) t)))
	(values (+ (hash-table-count flow)
		   (hash-table-count water))
		(hash-table-count water))))))

(test day17-test
  (multiple-value-bind
	(all stable)
      (solve-day17 (clay-to-map (parse-day17-input "day17.input")))
    (is (= 44743 all))
    (is (= 34172 stable))))
