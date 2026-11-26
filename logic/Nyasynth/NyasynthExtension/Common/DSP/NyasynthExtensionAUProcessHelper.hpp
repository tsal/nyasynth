//
//  NyasynthExtensionAUProcessHelper.hpp
//  NyasynthExtension
//
//  Created by Michael King on 11/26/26.
//

#pragma once

#import <AudioToolbox/AudioToolbox.h>
#import <AVFoundation/AVFoundation.h>

#include "NyasynthExtensionDSPKernel.hpp"

//MARK:- AUProcessHelper Utility Class
class AUProcessHelper
{
public:
    AUProcessHelper(NyasynthExtensionDSPKernel& kernel)
    : mKernel{kernel}
    {
    }
    
    /**
     Renders one buffer by passing the output channels and the host's event list to the Rust engine.
     Call it inside your internalRenderBlock.
     */
    void processWithEvents(AudioBufferList* outBufferList, AudioTimeStamp const *timestamp, AUAudioFrameCount frameCount, AURenderEvent const *events) {
        for (UInt32 channel = 0; channel < outBufferList->mNumberBuffers && channel < 2; ++channel) {
            if (outBufferList->mBuffers[channel].mData == nullptr) {
                outBufferList->mBuffers[channel].mData = mKernel.ownedOutputBuffer(channel);
                outBufferList->mBuffers[channel].mDataByteSize = frameCount * sizeof(float);
            }
        }

        if (outBufferList->mNumberBuffers < 2) {
            for (UInt32 channel = 0; channel < outBufferList->mNumberBuffers; ++channel) {
                std::fill_n((float*)outBufferList->mBuffers[channel].mData, frameCount, 0.f);
            }
            return;
        }

        AUEventSampleTime now = AUEventSampleTime(timestamp->mSampleTime);
        float *left = (float*)outBufferList->mBuffers[0].mData;
        float *right = (float*)outBufferList->mBuffers[1].mData;
        mKernel.process(left, right, now, frameCount, events);
    }
	
	// Block which subclassers must provide to implement rendering.
	AUInternalRenderBlock internalRenderBlock() {
		/*
		 Capture in locals to avoid ObjC member lookups. If "self" is captured in
		 render, we're doing it wrong.
		 */
		return ^AUAudioUnitStatus(AudioUnitRenderActionFlags 				*actionFlags,
								  const AudioTimeStamp       				*timestamp,
								  AUAudioFrameCount           				frameCount,
								  NSInteger                   				outputBusNumber,
								  AudioBufferList            				*outputData,
								  const AURenderEvent        				*realtimeEventListHead,
								  AURenderPullInputBlock __unsafe_unretained pullInputBlock) {
			
			if (frameCount > mKernel.maximumFramesToRender()) {
				return kAudioUnitErr_TooManyFramesToProcess;
			}
			
			/*
			 Important:
			 If the caller passed non-null output pointers (outputData->mBuffers[x].mData), use those.
			 
			 If the caller passed null output buffer pointers, process in memory owned by the Audio Unit
			 and modify the (outputData->mBuffers[x].mData) pointers to point to this owned memory.
			 The Audio Unit is responsible for preserving the validity of this memory until the next call to render,
			 or deallocateRenderResources is called.
			 
			 If your algorithm cannot process in-place, you will need to preallocate an output buffer
			 and use it here.
			 
			 See the description of the canProcessInPlace property.
			 */
			processWithEvents(outputData, timestamp, frameCount, realtimeEventListHead);
			
			return noErr;
		};
		
	}
private:
    NyasynthExtensionDSPKernel& mKernel;
};
