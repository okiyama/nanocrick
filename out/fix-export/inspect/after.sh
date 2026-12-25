#!/bin/bash
# after a loss of case 3: what the run says about its own kept epoch 1
B=$1; W=$2; rm -rf $W; mkdir -p $W/archive $W/cold; cd $W; cp -a $3 run
mv run/images archive/images; ln -s ../archive/images run/images; mv archive/images/epoch-1.img cold/; ln -s ../../cold/epoch-1.img archive/images/epoch-1.img
$B check run --epoch 1 | tail -1; echo "before: check --epoch 1"
$B export run --out cold/epoch-1.img; echo "export exit $?"
$B check run --epoch 1; echo "after: check --epoch 1 exit $?"
