(in-package :aoc18)

(defstruct unit
  (count 0 :type fixnum)
  (hp 0 :type fixnum)
  (weak '())
  (immune '())
  (attack 0 :type fixnum)
  (attack-type nil)
  (initiative 0 :type fixnum))

(defun effective-power (unit)
  (* (unit-count unit) (unit-attack unit)))

(defun potential-damage (attacker defender)
  (let ((a-type (unit-attack-type attacker))
	(d-immun (unit-immune defender))
	(d-weak (unit-weak defender))
	(base-dmg (effective-power attacker)))
    (cond
      ((find a-type d-immun :test #'equalp) 0)
      ((find a-type d-weak :test #'equalp) (* 2 base-dmg))
      (t base-dmg))))

(defun apply-dmg (unit dmg)
  (let* ((copy (copy-structure unit))
	 (units-killed (floor (/ dmg (unit-hp copy))))
	 (new-units (- (unit-count copy) units-killed)))
    (when (<= new-units 0)
      (return-from apply-dmg (values nil (unit-count copy))))
    (setf (unit-count copy) new-units)
    (values copy units-killed)))

(defun selection-order (u1 u2)
  (let ((ep1 (effective-power u1))
	(ep2 (effective-power u2)))
    (cond
      ((> ep1 ep2) t)
      ((= ep1 ep2) (> (unit-initiative u1) (unit-initiative u2))))))

(defun parse-unit-props (props)
  (let ((weak nil)
	(immune nil))
    (cl-ppcre:register-groups-bind (list) ("weak to ([^;]*)(;|$)" props)
      (when list
	(setf weak (cl-ppcre:split ", " list))))
    (cl-ppcre:register-groups-bind (list) ("immune to ([^;]*)(;|$)" props)
      (when list
	(setf immune (cl-ppcre:split ", " list))))
    (values weak immune)))

(defun parse-unit (line)
  (cl-ppcre:register-groups-bind ((#'parse-integer count hp) props (#'parse-integer attack) type (#'parse-integer initiative))
      ("(.*) units each with (.*) hit points \\((.*)\\) with an attack that does (.*) (.*) damage at initiative (.*)" line)
    (when props
      (multiple-value-bind (weak immune) (parse-unit-props props)
	(return-from parse-unit
	  (make-unit :count count :hp hp :weak weak :immune immune :attack attack :attack-type type :initiative initiative)))))
  (cl-ppcre:register-groups-bind ((#'parse-integer count hp attack) type (#'parse-integer initiative))
      ("(.*) units each with (.*) hit points with an attack that does (.*) (.*) damage at initiative (.*)" line)
    (make-unit :count count :hp hp :weak '() :immune '() :attack attack :attack-type type :initiative initiative)))

(defun parse-day24-input (path)
  (let* ((lines (remove-if #'empty-p (read-lines path)))
	 (immune '())
	 (infection '())
	 (current 'immune))
    (loop for line in lines do
	 (cond
	   ((string-equal "Immune System:" line) (setf current 'immune))
	   ((string-equal "Infection:" line) (setf current 'infection))
	   (t (let ((unit (parse-unit line)))
		(if (eql current 'immune)
		    (push unit immune)
		    (push unit infection))
		(unless unit
		  (format t "line: ~a~%~a~%" line (parse-unit line)))))))
    (values (make-array (length immune) :initial-contents (reverse immune))
	    (make-array (length infection) :initial-contents (reverse infection)))))

(defstruct game
  (immune #())
  (infection #()))

(defun parse-game (path)
  (multiple-value-bind (immune infection) (parse-day24-input path)
    (make-game :immune immune :infection infection)))

(defun print-game (g)
  (format t "Immune System:~%")
  (loop for i from 0 below (length (game-immune g)) do
       (when (aref (game-immune g) i)
	 (format t "Group ~a containt ~a units~%" (1+ i) (unit-count (aref (game-immune g) i)))))
  (format t "Infection:~%")
  (loop for i from 0 below (length (game-infection g)) do
       (when (aref (game-infection g) i)
	 (format t "Group ~a containt ~a units~%" (1+ i) (unit-count (aref (game-infection g) i))))))

(defun print-potential-dmg (aname attackers defenders)
  (loop for ai from 0 below (length attackers) do
       (loop for di from 0 below (length defenders) do
	    (when (and (aref attackers ai) (aref defenders di))
	      (format t "~a group ~a would deal defending group ~a ~a damage~%"
		      aname (1+ ai) (1+ di) (potential-damage (aref attackers ai) (aref defenders di)))))))

(defun other-tag (tag)
  (when (eql tag 'immune) (return-from other-tag 'infection))
  (when (eql tag 'infection) 'immune))

(defun arr-by-tag (tag immune infection)
  (if (eql tag 'immune) immune infection))

(defun imune-game-ended (g)
  (with-slots (immune infection) g
    (when (= (count-if-not #'null immune) 0)
      (return-from imune-game-ended 'infection))
    (when (= (count-if-not #'null infection) 0)
      (return-from imune-game-ended 'immune))))

(defun total-units-in-game (g)
  (+ (apply #'+ (map 'list #'unit-end-score (game-immune g)))
     (apply #'+ (map 'list #'unit-end-score (game-infection g)))))

(defun unit-end-score (u)
  (if u (unit-count u) 0))



(defun game-many-turns (g)
  (let ((current g)
	(previous-units (total-units-in-game g)))
    (loop while (not (imune-game-ended current)) do
	 (setf current (game-turn current))
	 (let ((current-units (total-units-in-game current)))
	   (if (= current-units previous-units)
	       (return-from game-many-turns 'loop)
	       (setf previous-units current-units))))
    (with-slots (immune infection) current
      (values (+ (apply #'+ (map 'list #'unit-end-score immune))
		 (apply #'+ (map 'list #'unit-end-score infection)))
	      (imune-game-ended current)))))

(test day24-part1
  (is (= 14854 (game-many-turns (parse-game "day24.input")))))

(defun apply-boost (g boost)
  (loop for unit across (game-immune g) do
       (incf (unit-attack unit) boost))
  g)

(defun game-turn (g)
  ;;(format t "TURN START~%")
  ;;(print-game g)
  ;;(format t "~%")
  ;;(print-potential-dmg "Infection" (game-infection g) (game-immune g))
  ;;(print-potential-dmg "Immune System" (game-immune g) (game-infection g))

  (let ((attacks (make-hash-table :test #'equalp))
	(infection-order (find-selection-order (game-infection g)))
	(immune-order (find-selection-order (game-immune g))))
    (select-all-targets 'infection (game-infection g) infection-order (game-immune g) attacks)
    (select-all-targets 'immune (game-immune g) immune-order (game-infection g) attacks)
    (loop for attack in (attack-order (game-immune g) (game-infection g)) do
	 (when (gethash attack attacks)
	   (with-slots (immune infection) g
	     (let* ((attacker (get-unit-by-tag attack immune infection))
		    (defender (get-unit-by-tag (gethash attack attacks) immune infection))
		    (defender-idx (cdr (gethash attack attacks)))
		    (defender-tag (car (gethash attack attacks)))
		    (dmg (and attacker defender (potential-damage attacker defender))))
	       (when (and attacker defender)
		 (multiple-value-bind (new-defender killed) (apply-dmg defender dmg)
		   ;; (format t "attack ~a of ~a killing ~a with dmg ~a vs hp ~a~%" attack (gethash attack attacks) killed dmg (unit-hp defender))
		   (setf (aref (arr-by-tag defender-tag immune infection) defender-idx) new-defender))))))))
  g)

(defun select-target (attacker defenders already-attacked)
  (let ((selected nil)
	(best-dmg 0)
	(selected-effective 0)
	(selected-initiative 0))
    (loop for i from 0 below (length defenders) do
	 (when (aref defenders i)
	   ;; TODO check for nil
	   (unless (find i already-attacked)
	     (let ((dmg (potential-damage attacker (aref defenders i)))
		   (effective (effective-power (aref defenders i)))
		   (initiative (unit-initiative (aref defenders i))))
	       ;; (format t "attacker ~a considers dealing ~a to effective ~a initiative ~a~%" attacker dmg effective initiative)
	       (when (> dmg 0)
		 (when (and (= dmg best-dmg) (= effective selected-effective) (> initiative selected-initiative))
		   (setf selected i
			 best-dmg dmg
			 selected-effective effective
			 selected-initiative initiative))
		 (when (and (= dmg best-dmg) (> effective selected-effective))
		   (setf selected i
			 best-dmg dmg
			 selected-effective effective
			 selected-initiative initiative))
		 (when (> dmg best-dmg)
		   (setf selected i
			 best-dmg dmg
			 selected-effective effective
			 selected-initiative initiative)))))))
    ;; (format t "~a selected ~a~%" attacker selected)
    selected))

(defun select-all-targets (tag attackers selection-order defenders map)
  ;;(assert (= (length attackers) (length selection-order)))
  (let ((attacked '()))
    (loop for ai in selection-order do
	 (when (aref attackers ai)
	   (let ((di (select-target (aref attackers ai) defenders attacked)))
	     (when di
	       (push di attacked)
	       (setf (gethash (cons tag ai) map) (cons (other-tag tag) di))))))
    map))

(defun find-selection-order (attackers)
  (labels
      ((get-real (u)
	 (aref attackers u))
       (selection-ord (u1 u2)
	 (selection-order (get-real u1) (get-real u2))))
    (let ((indexes '()))
      (loop for i from 0 below (length attackers) do
	   (when (get-real i)
	     (push i indexes)))
      (sort indexes #'selection-ord))))

(defun get-unit-by-tag (p immune infection)
  (if (eql 'immune (car p))
      (aref immune (cdr p))
      (aref infection (cdr p))))

(defun attack-order (immune infection)
  (let ((ret '()))
    (loop for i from 0 below (length immune) do
	 (when (aref immune i)
	   (push (cons 'immune i) ret)))
    (loop for i from 0 below (length infection) do
	 (when (aref infection i)
	   (push (cons 'infection i) ret)))
    (sort ret #'> :key #'(lambda (p) (unit-initiative  (get-unit-by-tag p immune infection))))))

(defun find-boost (path)
  (loop for boost from 0 do
       (multiple-value-bind (score who) (game-many-turns (apply-boost (parse-game path) boost))
	 (when (eql 'immune who)
	   (return-from find-boost (values score boost))))))

(test day24-part2
  (is (= 3467 (find-boost "day24.input"))))
