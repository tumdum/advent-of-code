(in-package :cl-user)

(asdf:defsystem #:aoc18
  :version "0.1"
  :description "Advent of Code 2018"
  :author "t"
  :depends-on (#:alexandria
	       #:cl-ppcre
	       #:1am
	       #:fare-memoization
	       #:cl-containers
	       #:cl-strings
	       #:cl-utilities
	       #:lparallel
	       #:priority-queue)
  :serial t
  :components ((:file "package")
	       (:file "day1")
	       (:file "day2")
	       (:file "day3")
	       (:file "day4")
	       (:file "day5")
	       (:file "day6")
	       (:file "day7")
	       (:file "day8")
	       (:file "day9")
	       (:file "day10")
	       (:file "day11")
	       (:file "day12")
	       (:file "day13")
	       (:file "day14")
	       (:file "day15")
	       (:file "day16")
	       (:file "day17")
	       (:file "day18")
	       (:file "day19")
	       (:file "day20")
	       (:file "day21")
	       (:file "day22")
	       (:file "day23")
	       (:file "day24")
	       (:file "day25")))
