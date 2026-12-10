(in-package :aoc18)

(defun parse-elf-re (input)
  (let ((curr '())
	(output (make-array 0 :fill-pointer 0))
	(rest input))
    (loop while (not (empty-p rest)) do
	 (let ((current-char (car rest))
	       (tail (cdr rest)))
	   (cond
	     ((equalp #\| current-char)
	      (when (not (empty-p curr))
		(vector-push-extend (reverse curr) output))
	      (when (equalp #\) (car tail))
		(vector-push-extend 'empty output))
	      (setf curr '()
		    rest tail))
	     ((equalp #\) current-char)
	      (when (not (empty-p curr))
		(vector-push-extend (reverse curr) output))
	      (return-from parse-elf-re (values output tail)))
	     ((equalp #\( current-char)
	      (multiple-value-bind (out new-rest) (parse-elf-re tail)
		(push out curr)
		(setf rest new-rest)))
	     (t (push current-char curr)
		(setf rest tail)))))
    (when (not (empty-p curr))
      (vector-push-extend (reverse curr) output))
    (values output rest)))

(defun read-day20-input (path)
  (coerce (string-right-trim (list #\Newline) (cl-ppcre:regex-replace "\\^" (cl-ppcre:regex-replace "\\$" (file-string path) "") "")) 'list))

(defun is-alternative (re)
  (vectorp re))

(defparameter *re-dirs* (make-hash-from-pairs (list (cons #\N (make-cord :x  0 :y -2))
						    (cons #\S (make-cord :x  0 :y  2))
						    (cons #\E (make-cord :x  2 :y  0))
						    (cons #\W (make-cord :x -2 :y  0)))))

(defparameter *door-dirs* (make-hash-from-pairs (list (cons #\N (cons (make-cord :x  0 :y -1) #\-))
						      (cons #\S (cons (make-cord :x  0 :y  1) #\-))
						      (cons #\E (cons (make-cord :x  1 :y  0) #\|))
						      (cons #\W (cons (make-cord :x -1 :y  0) #\|)))))

(defun walk-wrapper (re)
  (let ((rooms (make-hash-table :test #'equalp))
	(doors (make-hash-table :test #'equalp))
	(start (make-cord :x 0 :y 0)))
    (walk-elf-re (parse-elf-re (coerce re 'list)) (list start) rooms doors)
    (paths-to-rooms rooms doors start)))

(defun walk-elf-re (re pos visited doors)
  (declare (optimize (speed 3) (safety 1)))
  (loop for p in pos do (setf (gethash p visited) t))
  (if (is-alternative re)
      (progn
	(let ((new-poss '()))
	  (loop for p in pos do
	       (loop for d across re do
		    (let ((tmp (walk-elf-re d (list (copy-structure p)) visited doors)))
		      (setf new-poss (nconc new-poss tmp)))))
	  (return-from walk-elf-re (remove-duplicates new-poss :test #'equalp))))
      (when (listp re)
	(loop for d in re do
	     (if (characterp d)
		 (let ((new-poss '()))
		   (loop for p in pos do
			(let* ((new-pos (move-coord p (gethash d *re-dirs*)))
			       (door (gethash d *door-dirs*))
			       (new-door-pos (move-coord p (car door))))
			  (setf (gethash new-pos visited) t)
			  (setf (gethash new-door-pos doors) (cdr door))
			  (push new-pos new-poss)))
		   (setf pos (remove-duplicates new-poss :test #'equal)))
		 (progn
		   (assert (is-alternative d))
		   (let ((new-pos '()))
		     (loop for p in pos do
			  (let ((tmp (walk-elf-re d (list (copy-structure p)) visited doors)))
			    (setf new-pos (remove-duplicates (nconc new-pos tmp) :test #'equalp))))
		     (setf pos new-pos)))))))
  pos)

(defun re-bounding (rooms)
  (let ((minx most-positive-fixnum)
	(maxx most-negative-fixnum)
	(miny most-positive-fixnum)
	(maxy most-negative-fixnum))
    (loop for c being the hash-key of rooms do
	 (with-slots (x y) c
	   (setf minx (min minx x))
	   (setf maxx (max maxx x))
	   (setf miny (min miny y))
	   (setf maxy (max maxy y))))
    (list minx maxx miny maxy)))

(defun draw-elf-re (l)
  (let* ((rooms (nth 0 l))
	 (doors (nth 1 l))
	 (bbox (re-bounding rooms))
	 (minx (1- (nth 0 bbox)))
	 (maxx (1+ (nth 1 bbox)))
	 (miny (1- (nth 2 bbox)))
	 (maxy (1+ (nth 3 bbox))))
    (loop for y from miny to maxy do
	 (loop for x from minx to maxx do
	      (let ((pos (make-cord :x x :y y)))
		(cond
		  ((gethash pos rooms) (format t "."))
		  ((gethash pos doors) (format t "~a" (gethash pos doors)))
		  (t (format t "#")))))
	 (format t "~%"))))

(defun free-neighbours-re (rooms doors pos)
  (declare (optimize (speed 3) (safety 1)))  
  (let ((ret '()))
    (loop for dir in *ent-neighbours* do
	 (let ((new-pos (move-coord pos dir)))
	   (when (or (gethash new-pos rooms) (gethash new-pos doors))
	     (push new-pos ret))))
    ret))

(defun find-path-re (from to rooms doors)
  (declare (optimize (speed 3) (safety 1)))
  (let ((to-visit (free-neighbours-re rooms doors from))
	(pred (make-hash-table :test #'equalp)))
    (loop for p in to-visit do
	 (setf (gethash p pred) from))
    (block outer
      (loop while (consp to-visit) do
	   (let* ((next (pop to-visit))
		  (neighbours (free-neighbours-re rooms doors next))
		  (unseen (remove-if #'(lambda (p) (gethash p pred)) neighbours)))
	     (loop for p in unseen do
		  (setf (gethash p pred) next)
		  (when (equalp p to)
		    (return-from outer)))
	     (setf to-visit (nconc to-visit unseen)))))
    (when (not (gethash to pred))
      (return-from find-path-re '()))
    (let ((path '())
	  (current to))
      (loop while (not (equalp current from)) do
	   (push current path)
	   (setf current (gethash current pred)))
      path)))

(defun doors-on-path (path all-doors)
  (declare (optimize (speed 3) (safety 1)))
  (count-if #'(lambda (pos) (gethash pos all-doors)) path))

(defun paths-to-rooms (rooms doors start)
  (declare (optimize (speed 3) (safety 1)))  
  (let* ((dests (alexandria:shuffle (loop for room being the hash-key of rooms collecting room)))
	 (paths (lparallel:pmapcar #'(lambda (room) (find-path-re start room rooms doors)) dests))
	 (doors-on-path (lparallel:pmapcar #'(lambda (p) (doors-on-path p doors)) paths))
	 (far-rooms (count-if #'(lambda (p) (>= (the fixnum p) 1000)) doors-on-path))
	 (max-doors (apply #'max doors-on-path)))
    (values max-doors far-rooms)))

(test day20
  (multiple-value-bind (part1 part2) (walk-wrapper (coerce (read-day20-input "day20.input") 'string))
    (is (= 4308 part1))
    (is (= 8528 part2))))
