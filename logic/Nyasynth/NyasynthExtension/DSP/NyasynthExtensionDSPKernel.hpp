//
//  NyasynthExtensionDSPKernel.hpp
//  NyasynthExtension
//
//  Created by Michael King on 11/26/26.
//

#pragma once

#import <AudioToolbox/AudioToolbox.h>
#import <algorithm>
#import <cstdint>
#import <vector>

#import "nyasynth.h"

/*
 NyasynthExtensionDSPKernel
 As a non-ObjC class, this is safe to use from render thread.
 */
class NyasynthExtensionDSPKernel {
public:
    void setEngine(NyasynthEngine *engine) {
        mEngine = engine;
    }

    void initialize(double inSampleRate) {
        nyasynth_set_sample_rate(mEngine, (float)inSampleRate);
        mOwnedLeft.assign(mMaxFramesToRender, 0.f);
        mOwnedRight.assign(mMaxFramesToRender, 0.f);
    }

    void deInitialize() {
        nyasynth_all_notes_off(mEngine);
        mOwnedLeft = std::vector<float>();
        mOwnedRight = std::vector<float>();
    }

    float *ownedOutputBuffer(UInt32 channel) {
        return channel == 0 ? mOwnedLeft.data() : mOwnedRight.data();
    }

    // MARK: - Bypass
    bool isBypassed() {
        return mBypassed;
    }

    void setBypass(bool shouldBypass) {
        mBypassed = shouldBypass;
    }

    // MARK: - Parameter Getter / Setter
    void setParameter(AUParameterAddress address, AUValue value) {
        if (address > UINT32_MAX) {
            return;
        }
        nyasynth_set_param(mEngine, (uint32_t)address, value);
    }

    AUValue getParameter(AUParameterAddress address) {
        if (address > UINT32_MAX) {
            return 0.f;
        }
        return nyasynth_get_param(mEngine, (uint32_t)address);
    }

    // MARK: - Max Frames
    AUAudioFrameCount maximumFramesToRender() const {
        return mMaxFramesToRender;
    }

    void setMaximumFramesToRender(const AUAudioFrameCount &maxFrames) {
        mMaxFramesToRender = maxFrames;
    }

    // MARK: - Musical Context
    void setMusicalContextBlock(AUHostMusicalContextBlock contextBlock) {
        mMusicalContextBlock = contextBlock;
    }

    void process(float *left, float *right, AUEventSampleTime bufferStartTime, AUAudioFrameCount frameCount, AURenderEvent const *events) {
        if (mBypassed) {
            std::fill_n(left, frameCount, 0.f);
            std::fill_n(right, frameCount, 0.f);
            return;
        }

        double tempo = 120.0;
        if (mMusicalContextBlock) {
            mMusicalContextBlock(&tempo,
                                 nullptr /* timeSignatureNumerator */,
                                 nullptr /* timeSignatureDenominator */,
                                 nullptr /* currentBeatPosition */,
                                 nullptr /* sampleOffsetToNextBeat */,
                                 nullptr /* currentMeasureDownbeatPosition */);
        }

        nyasynth_render(mEngine, left, right, frameCount, events, bufferStartTime, (float)tempo);
    }

    // MARK: - Member Variables
    AUHostMusicalContextBlock mMusicalContextBlock;

    bool mBypassed = false;
    AUAudioFrameCount mMaxFramesToRender = 1024;

    NyasynthEngine *mEngine = nullptr;

    std::vector<float> mOwnedLeft;
    std::vector<float> mOwnedRight;
};
